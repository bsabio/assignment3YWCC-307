# assignment3YWCC-307

This repository will host a small Rust-written microkernel OS for learning and experimentation.

Getting started (Linux):

1. Install Rust toolchain and components:

	- rustup default stable
	- rustup component add rust-src llvm-tools-preview

2. Install bootimage (used for building bootable images):

	cargo install bootimage

3. Build the kernel (from repo root):

	cargo bootimage -p kernel

4. Run in QEMU:

	bootimage run

What's included:

- Workspace Cargo.toml
- `kernel/` crate: minimal no_std/no_main kernel skeleton

Next steps planned:

- Add SMP initialization, virtio drivers, and a TCP/IP stack (smoltcp or similar).
- Add CI and automated QEMU tests.
