# The system the shell's e2e is played on away from the workstation: the workstation's own, Fedora 45,
# with what scripts/headless.sh, scripts/e2e.sh and the scenarios call. The one list of these packages.
# Run by scripts/e2e_in_container.sh, on GitHub's runners as on a workstation.
FROM registry.fedoraproject.org/fedora:45
# The session: GNOME, its tray extension, its portals, its settings; a sound server; the buses.
# The page: WebKitGTK, its WebDriver (webkitgtk6.0), its players' codecs. The scenarios: ImageMagick, the
# clipboard, cmp. The words drawn: the workstation's fonts and every language of the C library.
# The tray's library is libappindicator, scripts/bootstrap.sh's for Fedora: Ayatana's, opened first where both
# are, says on stderr at each start that it is deprecated, and the run wants nothing there.
# A mirror under 200 kB/s for 15 s is left for the next one: dnf keeps one at 1 kB/s by default.
RUN dnf install -y -q --setopt=install_weak_deps=False --setopt=minrate=200k --setopt=timeout=15 \
      gnome-shell gnome-shell-extension-appindicator gnome-control-center \
      xdg-desktop-portal xdg-desktop-portal-gnome xdg-desktop-portal-gtk gsettings-desktop-schemas \
      pipewire pipewire-utils pipewire-pulseaudio pipewire-gstreamer wireplumber pulseaudio-utils \
      at-spi2-core dbus-daemon dbus-tools glib2 fuse3 systemd bubblewrap \
      webkitgtk6.0 webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel \
      gstreamer1-plugins-good gstreamer1-plugins-bad-free gstreamer1-plugin-libav \
      ImageMagick wl-clipboard diffutils file findutils procps-ng util-linux which \
      python3 python3-gobject-base git gcc pkgconf-pkg-config tar uv \
      adwaita-sans-fonts adwaita-mono-fonts google-noto-sans-vf-fonts google-noto-serif-vf-fonts \
      google-noto-sans-mono-vf-fonts google-noto-color-emoji-fonts glibc-all-langpacks && dnf clean all
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.99.0 \
    && cargo install tauri-driver --locked --version 2.1.0 && rm -rf /opt/cargo/registry
# A user as on the workstation, never root, who may write where nobody should: the scenarios close folders to it.
ARG WHO=1000
RUN useradd --create-home --uid "$WHO" e2e && install -d -o e2e /cache
ENV USER=e2e LANG=C.UTF-8 CARGO_HOME=/cache/cargo CARGO_TARGET_DIR=/cache/target UV_CACHE_DIR=/cache/uv
USER e2e
WORKDIR /kitokey/modules/shell
