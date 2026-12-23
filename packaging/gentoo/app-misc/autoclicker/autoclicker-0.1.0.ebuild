# Copyright 2026 Gentoo Authors
# Distributed under the terms of the GNU General Public License v2

EAPI=8

inherit cargo desktop

CRATES="
    ashpd-0.14.3 async-trait-0.1.92 autocfg-1.5.2 bitflags-2.13.2
    bumpalo-3.20.4 bytes-1.12.2 cc-1.15.0 cfg-if-1.0.5
    downcast-rs-1.2.1 endi-1.1.1 errno-0.3.15 fastrand-2.5.0
    find-msvc-tools-0.1.18 futures-core-0.3.34 futures-io-0.3.34 futures-macro-0.3.34
    futures-task-0.3.34 futures-util-0.3.34 getrandom-0.4.4 hex-0.4.3
    js-sys-0.3.107 libc-0.2.192 linux-raw-sys-0.12.1 memchr-2.8.4
    memoffset-0.9.1 mio-1.2.6 once_cell-1.21.4 ordered-stream-0.2.1
    pin-project-lite-0.2.19 pkg-config-0.3.34 proc-macro2-1.0.107 quick-xml-0.41.0
    quote-1.0.47 r-efi-7.2.0 rustix-1.1.7 rustversion-1.0.23
    serde-1.0.230 serde_core-1.0.230 serde_derive-1.0.230 serde_repr-0.1.21
    shlex-2.0.1 signal-hook-registry-1.4.9 slab-0.4.12 smallvec-1.16.7
    socket2-0.6.7 syn-3.0.10 tempfile-3.27.0 tokio-1.55.0
    uds_windows-1.2.1 unicode-ident-1.0.27 uuid-1.30.0 wasi-0.11.1+wasi-snapshot-preview1
    wasm-bindgen-0.2.130 wasm-bindgen-macro-0.2.130 wasm-bindgen-macro-support-0.2.130 wasm-bindgen-shared-0.2.130
    wayland-backend-0.3.17 wayland-client-0.31.15 wayland-protocols-0.32.13 wayland-protocols-wlr-0.3.12
    wayland-scanner-0.31.11 wayland-sys-0.31.11 windows-link-0.2.1 windows-link-0.101.0
    windows-sys-0.61.2 windows-sys-0.101.0 winnow-1.0.5 zbus-6.8.0
    zbus_macros-6.8.0 zbus_utils-6.2.0 zcheapstr-1.4.0 zocket-0.2.1
    zruntime-0.2.5
"

DESCRIPTION="Lightweight autoclicker with GTK4, X11 and Wayland support"
HOMEPAGE="https://github.com/testatanucleare13-create/autoclicker-vibecoded"
AUTOCOMMIT="92858dbdd6f90d6ac386a36a304ee200d362eaab"
SRC_URI="https://github.com/testatanucleare13-create/autoclicker-vibecoded/archive/${AUTOCOMMIT}.tar.gz -> ${P}.tar.gz
    $(cargo_crate_uris)"
S="${WORKDIR}/autoclicker-vibecoded-${AUTOCOMMIT}"

LICENSE="MIT Apache-2.0 BSD-2 BSD ISC ZLIB MPL-2.0"
SLOT="0"
KEYWORDS="~amd64 ~arm64"
IUSE=""


DEPEND="
    gui-libs/gtk:4
    x11-libs/libX11
    x11-libs/libXtst
    dev-libs/libei
"
RDEPEND="${DEPEND}"
BDEPEND="
    dev-lang/rust
    virtual/pkgconfig
"

src_install() {
    dobin target/release/autoclicker
    domenu packaging/autoclicker.desktop
    newicon -s scalable packaging/autoclicker.svg autoclicker.svg
}
