use crate::cgpaddr::CgpAddr;
use crate::testing::{parsed, printed};

/// `body` as @f after CodeGenPrepare for x86-m16, its integers native up to
/// `native`.
fn after(
    native: &str,
    body: &str,
) -> String {
    with_attributes(native, "", body)
}

fn with_attributes(
    native: &str,
    attributes: &str,
    body: &str,
) -> String {
    let mut module = parsed(&format!(
        "target datalayout = \"e-p:16:16-i32:16-i64:16-{native}\"\n\
         declare void @llvm.memset.p0.i16(ptr, i8, i16, i1)\n\
         declare void @use(ptr)\n\
         define void @f(i8 %v) {attributes} {{\n{body}  call void @use(ptr %a)\n  ret void\n}}\n"
    ));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(CgpAddr);
    manager.run_module(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::default())).unwrap();
    printed(&module)
}

const DWORDS: &str = "n8:16:32";

fn filled(
    object: &str,
    fill: &str,
) -> String {
    format!("  %a = alloca {object}\n  call void @llvm.memset.p0.i16({fill})\n")
}

/// bintree's cleared `int t[903]` was 903 `stosw` at m16 -O2: 1806 bytes are
/// no whole number of dwords. The object is 1808 bytes, and so is the fill.
#[test]
fn a_fill_of_a_whole_object_ends_on_a_word() {
    let text = after(DWORDS, &filled("[903 x i16], align 2", "ptr %a, i8 0, i16 1806, i1 false"));
    assert!(text.contains("alloca [1808 x i8], align 2") && text.contains("i16 1808, i1 false"), "{text}");
    // the byte is any
    let text = after(DWORDS, &filled("[7 x i8], align 1", "ptr %a, i8 %v, i16 7, i1 false"));
    assert!(text.contains("alloca [8 x i8], align 1") && text.contains("i8 %v, i16 8, i1 false"), "{text}");
}

/// The bytes after a fill that stops short are the program's, and a volatile
/// fill writes what it says.
#[test]
fn a_fill_that_stops_short_and_a_volatile_one_keep_their_length() {
    for (object, fill) in [
        ("[903 x i16], align 2", "ptr %a, i8 0, i16 1804, i1 false"),
        ("[903 x i16], align 2", "ptr %a, i8 0, i16 1806, i1 true"),
        ("[452 x i32], align 2", "ptr %a, i8 0, i16 1808, i1 false"),
    ] {
        let text = after(DWORDS, &filled(object, fill));
        assert!(text.contains(object) && text.contains(&fill[fill.find("i8").unwrap()..]), "{text}");
    }
}

/// A fill from the middle grows where it starts on a word of the object; from
/// between two (dot.nib's 126 bytes at 2) its dwords would all be misaligned.
#[test]
fn a_fill_from_the_middle_grows_from_a_word() {
    let from = |offset: u32| {
        after(
            DWORDS,
            &format!(
                "  %a = alloca [142 x i8], align 2\n  %p = getelementptr inbounds i8, ptr %a, i16 {offset}\n  \
                 call void @llvm.memset.p0.i16(ptr %p, i8 0, i16 {}, i1 false)\n",
                142 - offset
            ),
        )
    };
    let text = from(4);
    assert!(text.contains("alloca [144 x i8]") && text.contains("i16 140, i1 false"), "{text}");
    let text = from(2);
    assert!(text.contains("alloca [142 x i8]") && text.contains("i16 140, i1 false"), "{text}");
}

/// Two fills of one object pad it once.
#[test]
fn two_fills_of_an_object_pad_it_once() {
    let fill = "  call void @llvm.memset.p0.i16(ptr %a, i8 0, i16 102, i1 false)\n";
    let text = after(DWORDS, &format!("  %a = alloca i16, i16 51\n{fill}  call void @use(ptr %a)\n{fill}"));
    assert!(text.contains("alloca [104 x i8], align 2"), "{text}");
    assert_eq!(text.matches("i16 104, i1 false").count(), 2, "{text}");
}

/// BASIC's 18-byte array descriptor is five stores at -O2, padded or not: the
/// fifth was a dword with its prefix for a word, 3 bytes in 11 programs.
#[test]
fn stores_with_one_at_the_end_keep_their_length() {
    let text = after(DWORDS, &filled("[18 x i8], align 2", "ptr %a, i8 0, i16 18, i1 false"));
    assert!(text.contains("alloca [18 x i8]") && text.contains("i16 18, i1 false"), "{text}");
}

/// At size real mode fills with `rep stosw`: jpeg_fixed.bas's descriptors,
/// whole words, were padded for nothing and pushed the frame past the short
/// displacements (16 bytes of image). An odd length was `rep stosb`.
#[test]
fn at_size_a_fill_of_whole_words_keeps_its_length() {
    let text = with_attributes(DWORDS, "optsize", &filled("[18 x i8], align 2", "ptr %a, i8 0, i16 18, i1 false"));
    assert!(text.contains("alloca [18 x i8]") && text.contains("i16 18, i1 false"), "{text}");
    let text = with_attributes(DWORDS, "optsize", &filled("[101 x i8], align 1", "ptr %a, i8 0, i16 101, i1 false"));
    assert!(text.contains("alloca [102 x i8]") && text.contains("i16 102, i1 false"), "{text}");
}

/// 99 bytes are filled by the word to 100, their last 3 by one store of 8 to
/// 104: the object holds both, whichever comes last.
#[test]
fn an_object_holds_the_longest_of_its_fills() {
    let whole = "  call void @llvm.memset.p0.i16(ptr %a, i8 0, i16 99, i1 false)\n";
    let tail = "  call void @llvm.memset.p0.i16(ptr %p, i8 0, i16 3, i1 false)\n";
    for (first, last) in [(whole, tail), (tail, whole)] {
        let object = "  %a = alloca [99 x i8], align 2\n  %p = getelementptr inbounds i8, ptr %a, i16 96\n";
        let body = format!("{object}{first}  call void @use(ptr %a)\n{last}");
        let text = with_attributes("n8:16:32:64", "optsize", &body);
        assert!(text.contains("alloca [104 x i8], align 2"), "{text}");
        assert!(text.contains("i16 100, i1 false") && text.contains("i16 8, i1 false"), "{text}");
    }
}

/// Bytes are all an 8-bit target has.
#[test]
fn a_target_of_bytes_pads_nothing() {
    let text = after("n8", &filled("[7 x i8], align 1", "ptr %a, i8 0, i16 7, i1 false"));
    assert!(text.contains("alloca [7 x i8]") && text.contains("i16 7, i1 false"), "{text}");
}
