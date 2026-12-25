//! The cross gcc and qemu a test that runs our objects under qemu needs; a
//! missing one is an environment fault, never a failure of the code.

#[path = "../../../../driver/llrm-cc/tests/common/env_fault.rs"]
mod env_fault;

pub fn require() {
    env_fault::require_commands(
        &["aarch64-linux-gnu-gcc", "qemu-aarch64"],
        "apt install gcc-aarch64-linux-gnu qemu-user",
    );
}
