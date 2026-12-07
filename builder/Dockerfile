# Linux Factory builder image: mkosi + every package manager it needs (through
# mkosi's default tools tree). Used automatically by `lf build` on Windows,
# macOS, or Linux hosts without mkosi. xorriso (libisoburn), mtools and dosfstools
# assemble the ISO; openssl and sbsigntools make and use the Secure Boot keys.
FROM archlinux:latest

RUN pacman -Syu --noconfirm --needed \
        python git bubblewrap systemd qemu-img util-linux dosfstools mtools \
        e2fsprogs btrfs-progs xfsprogs squashfs-tools cpio zstd xz libisoburn \
        openssl sbsigntools \
    && pacman -Scc --noconfirm

ARG MKOSI_VERSION=v25.3
RUN git clone --depth 1 --branch "${MKOSI_VERSION}" https://github.com/systemd/mkosi /opt/mkosi \
    && ln -s /opt/mkosi/bin/mkosi /usr/local/bin/mkosi

WORKDIR /work
CMD ["mkosi", "--help"]
