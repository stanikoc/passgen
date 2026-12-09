# passgen

Random easy to type passwords like `xK7ma-Qp2Rt-9wZbE`.

## Install

**1. Install Rust** (skip if you have it), then **restart your terminal**:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Windows: download and run `rustup-init.exe` from https://rustup.rs instead.

**2. Install passgen:**

```sh
cargo install --git https://github.com/stanikoc/passgen --locked
```

Done. `passgen` now works from any directory.

## Use

```sh
passgen        # print a password
passgen -c     # copy it to the clipboard
```

Linux only: `-c` needs `wl-copy` (Wayland, package `wl-clipboard`) or
`xclip` (X11). macOS and Windows work out of the box.

## How to remove

```sh
cargo uninstall passgen
```
