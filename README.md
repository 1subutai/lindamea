# lindamea

A fast, memory-safe Linux RAM dump parser written in Rust. It reads raw and LiME memory images and recovers forensic artifacts using heuristics, without depending on tools such as Volatility.

> Work in progress. Built as a learning project to understand memory forensics and Linux kernel structures. AI assistance was used for explanations; I write and test the code myself.

## Status

- [x] Memory-mapped loader for LiME and raw images
- [x] Bash history scanner (heuristic)
- [ ] Kernel profile from BTF (`task_struct` offsets)
- [ ] Process list (walking `task_struct`)
- [ ] Hidden process detection (list walk vs. pool scan)
- [ ] Kernel module list and hidden module detection
- [ ] Open network sockets
- [ ] Virtual-to-physical translation (x86_64 page tables)

## Install

Download `lindamea.exe` from the Releases page, or build from source:

```
cargo install --git https://github.com/1subutai/lindamea
```

Requires a stable Rust toolchain.

## Usage

```
cargo run --release -- bash <image>
```

Example output (offset, Unix timestamp, command):

```
0x8  1796500000  ls -la /etc
0x20  1796500060  whoami
```

## How it works

**Loader.** The image is memory-mapped, so large dumps are not read into RAM. If the file starts with the LiME magic `0x4C694D45`, the 32-byte range headers are parsed to map physical addresses to file offsets. Otherwise the file is treated as one contiguous raw image starting at physical address 0.

**Bash history scanner.** Scans the whole image for the timestamped history format (`#<10-digit Unix time>\n<command>\n`), validates that the command line is printable ASCII, then sorts and deduplicates the hits. No kernel profile is needed.

## Limitations

- Hits are not yet attributed to a process.
- Bash only stores timestamp lines when `HISTTIMEFORMAT` is set. Without it, there is nothing for this scanner to match.
- Heuristic scanning can produce false positives on noisy images.
- Only Linux on x86_64 is planned.

## Build

Requires a stable Rust toolchain.

```
cargo build --release
```

## Roadmap

Next steps are the kernel profile and the process list, then module and socket recovery.
