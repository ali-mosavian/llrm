# Sourced (sh or bash) by the A/B drivers: `ab_env_check || exit 2`.
# Refuses an LLRM_* variable outside AB_ENV_OK (tool locations) unless $AB_ALLOW_ENV names it; prints the others.
# A switch that changes the pipeline on one side gave a false second cause (LLRM_WASM_BACKEND_ONLY skipped the mid-end).
# LLRM_DEBUG (unroll, runs, time, counts, checks) and LLRM_MIR_STAGES print only: objects md5-equal with and without, 4 programs, -O2, tip dist 533a91b1b8,
# 2026-11-05 (stderr 0.5-80 KB and 45-51 stage files, so the var acted). Other LLRM_DEBUG values are not proven.
# LLRM_LLC is not here: llrm-cc runs it instead of the llc beside it, so an A/B with it exported ran one backend on both sides and read SAME
# (2026-11-28, a wrapper over two dists: 240 of 240 objects "same" where 231 differ). A tool of one build allows it itself.
# LLRM_BUILD_*, LLRM_M68K_STAMP and LLRM_ROOT are what `cargo test` and `cargo run` export of their build: read by `env!` only, they act on no run.
# llrmbin.assert_clean_env reads this list: keep it one quoted line.
AB_ENV_OK=" LLRM_ARM64_SYSROOT LLRM_BIN LLRM_BUILD_DIRTY LLRM_BUILD_INCREMENTAL LLRM_BUILD_SHA LLRM_M68K_STAMP LLRM_ROOT LLRM_CC LLRM_CC_DIR LLRM_CC_OPT LLRM_CC_REF_CLANG LLRM_CC_REF_FLAGS LLRM_CC_REF_LINK LLRM_CC_REF_TRIPLE LLRM_CC_RUN LLRM_CC_TARGET LLRM_CLANG_M16 LLRM_CLANG_M68K LLRM_CLANG_WASM LLRM_DEBUG LLRM_EXPECT_BASE_SHA LLRM_EXPECT_SHA LLRM_MEMORY_LIMIT_KB LLRM_MIR_STAGES LLRM_NO_BUILD LLRM_PIN_BIN LLRM_PIN_CLANG LLRM_PIN_LLC LLRM_TRIPLE "

# tool_env.TOOL_VARS (runner.env's tool locations) are tool paths too: tool_env.py prints the one list. bash sets BASH_SOURCE; sh sourced from tools/X.sh or tools/ab/X.sh finds it by $0.
_ab_self=${BASH_SOURCE:-$0}
_ab_tools=$(for _d in "$(dirname "$_ab_self")" "$(dirname "$_ab_self")/.."; do [ -f "$_d/tool_env.py" ] && python3 "$_d/tool_env.py" --vars && break; done)

ab_env_check() {
  [ -n "$_ab_tools" ] || { echo "ab_env: no TOOL_VARS found beside ab_env.sh (tools/tool_env.py)" >&2; return 2; }
  _lines=$(env | sort | grep '^LLRM_') || return 0
  _rc=0 _ifs=$IFS
  IFS='
'
  for _l in $_lines; do
    _n=${_l%%=*}
    case "$AB_ENV_OK $_ab_tools ${AB_ALLOW_ENV:+ $AB_ALLOW_ENV }" in
      *" $_n "*) echo "ab_env: env: $_l" >&2 ;;
      *) echo "ab_env: $_l changes the pipeline; unset it, or name it in AB_ALLOW_ENV if both sides are meant to run it" >&2; _rc=2 ;;
    esac
  done
  IFS=$_ifs
  return $_rc
}
