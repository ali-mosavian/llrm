/* The QB synthesizer's module driver (src/plat/synth/synth.c): no bench program reaches it, since the host build has no
   audio device. Fixed notes, every wave, filter, the room, FM and layers, mono then stereo, rendered for argv[1] seconds;
   prints the samples' FNV-1a hash, which every compiler's synth.o must match. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "plat/synth/synth.h"

enum { RATE = 44100, CHUNK = 512 };

static Synth s;
static unsigned beat;

static DevVoice note(const unsigned n)
{
    static const unsigned hz[] = {131, 165, 196, 262, 330, 392, 523, 659};
    DevVoice v = {0};
    v.hertz = hz[(n * 3 + beat) % 8];
    v.wave = (unsigned char)(n % 5);
    v.width = (unsigned short)(1024 + 512 * (n % 5));
    v.envelope = (unsigned short)(0x1000 * (n % 4) + 0x0400 + 0x00a0 + (n % 16));
    v.volume = 12;
    v.filter = (unsigned char)(n % 4);
    v.cutoff = (unsigned short)(400 + 300 * (n % 7));
    v.resonance = (unsigned char)(n % 16);
    v.gate = (unsigned char)((beat + n) % 4 != 3);
    v.trigger = (unsigned char)(beat & 1);
    v.ratio = (unsigned char)(n % 4);
    v.depth = (unsigned char)(3 + n % 9);
    v.fall = 0x48;
    v.feedback = (unsigned char)(n % 8);
    v.vibrato = (unsigned char)(n % 6);
    v.glide = (unsigned char)(n % 3);
    v.spread = (unsigned char)(n % 2 ? 4 : 0);
    v.reverb = (unsigned char)(n % 2 ? 8 : 0);
    v.pan = (unsigned char)(1 + n % 15);
    v.fine = (unsigned char)(n == 5 ? 37 : 0);
    v.sweep = (unsigned short)(n % 3 ? 0 : 2000);
    v.swept = 6;
    v.tremolo = (unsigned char)(n % 4);
    v.wobble = (unsigned char)(n % 3);
    return v;
}

static void tick(void)
{
    beat++;
    for (unsigned n = 0; n < 8; n++) {
        DevVoice v[2] = {note(n), note(n + 8)};
        v[0].layers = (unsigned char)(n == 2);
        synth_voice(&s, n, v);
    }
    synth_tone(&s, beat % 5 ? 0 : 440 + 20 * (beat % 7));
}

int main(const int argc, char **const argv)
{
    const long frames = (argc > 1 ? atol(argv[1]) : 3) * RATE;
    int16_t out[2 * CHUNK];
    uint64_t hash = 1469598103934665603u;

    synth_init(&s, RATE);
    synth_clock(&s, tick, 16 * 8); /* eight notes a second */
    tick();
    for (long done = 0; done < 2 * frames; done += CHUNK) {
        const int stereo = done >= frames;
        if (stereo)
            synth_render_stereo(&s, out, CHUNK);
        else
            synth_render(&s, out, CHUNK);
        for (int i = 0; i < (stereo ? 2 : 1) * CHUNK; i++)
            hash = (hash ^ (uint16_t)out[i]) * 1099511628211u;
    }
    printf("%016llx %ld\n", (unsigned long long)hash, 2 * frames);
    return 0;
}
