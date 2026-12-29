# QEMU with plugins that see every instruction and every address in memory, and AFL++. Debian's QEMU can't load plugins. It runs the finished
# program for x86-64 on any machine. Only this step has a network.
FROM debian@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
RUN apt-get update -qq && apt-get install -y -qq bzip2 ca-certificates curl gcc g++ libc6-dev libglib2.0-dev make ninja-build pkg-config python3 python3-venv xz-utils > /dev/null
RUN curl -sfL -o /qemu.tar.xz https://download.qemu.org/qemu-10.0.13.tar.xz \
    && echo "4a59b74dac7ead8b162a7c4595dcbbeebe989b90c89cfe6bb4dec5447342f6fa  /qemu.tar.xz" | sha256sum -c \
    && mkdir /qemu && tar -xJf /qemu.tar.xz -C /qemu --strip-components=1 && rm /qemu.tar.xz \
    && mkdir /build && cd /build \
    && /qemu/configure --target-list=x86_64-linux-user --enable-plugins --disable-system --disable-docs --disable-tools --disable-werror > /dev/null \
    && ninja -j4 qemu-x86_64 > /dev/null && cp qemu-x86_64 /usr/local/bin/
# Only afl-fuzz itself. AFL++ has a QEMU of its own, but that is too old for the instructions that Rattle's library uses.
RUN apt-get install -y -qq gawk git > /dev/null && git init -q /afl && cd /afl \
    && git fetch -q --depth 1 https://github.com/AFLplusplus/AFLplusplus 8cfa1e1db0975a68b5c7713cebbfa4220fc2db04 && git checkout -q FETCH_HEAD \
    && make -j3 NO_NYX=1 afl-fuzz > /dev/null
ENV PATH=/afl:$PATH AFL_PATH=/afl
COPY watch.c cover.c server.c /
RUN for it in watch cover; do gcc -O2 -Wall -shared -fPIC -I/qemu/include/qemu $(pkg-config --cflags glib-2.0) -o /$it.so /$it.c || exit 1; done \
    && gcc -O2 -Wall -o /server /server.c
