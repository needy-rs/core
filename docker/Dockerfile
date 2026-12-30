FROM notfl3/cargo-apk@sha256:6b70dabc44ef283b9533ff5f49ccd246579ee1b4204691bf5ab322c5846dbc0b AS apk

FROM rust:1.93.1-trixie@sha256:ecbe59a8408895edd02d9ef422504b8501dd9fa1526de27a45b73406d734d659 AS tools
RUN apt-get update && apt-get install -y --no-install-recommends \
    python3 python3-pil python3-yaml python3-tqdm ffmpeg zstd libasound2-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /workspace
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 TZ=UTC LC_ALL=C.UTF-8

FROM tools AS windows
RUN apt-get update && apt-get install -y --no-install-recommends clang lld llvm cmake ninja-build \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-msvc \
    && cargo install --locked cargo-xwin --version 0.24.2 \
    && rm -rf /usr/local/cargo/registry

FROM tools AS mobile
RUN rustup toolchain install 1.87.0 --profile minimal --target aarch64-linux-android,armv7-linux-androideabi
COPY --from=apk /usr/local/cargo/bin/cargo-quad-apk /usr/local/cargo/bin/
COPY --from=apk /opt/android-sdk-linux /opt/android-sdk-linux
COPY --from=apk /usr/local/android-ndk-r25 /usr/local/android-ndk-r25
COPY --from=apk /usr/lib/jvm/java-8-openjdk /usr/lib/jvm/java-8-openjdk
COPY --from=apk /etc/java-8-openjdk /etc/java-8-openjdk
ENV ANDROID_HOME=/opt/android-sdk-linux NDK_HOME=/usr/local/android-ndk-r25 JAVA_HOME=/usr/lib/jvm/java-8-openjdk
ENV PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/31.0.0:$PATH"
RUN java -version && cargo quad-apk --help && apksigner version

FROM mobile AS all
RUN apt-get update && apt-get install -y --no-install-recommends clang lld llvm cmake ninja-build \
    && rm -rf /var/lib/apt/lists/*
COPY --from=windows /usr/local/cargo/bin/cargo-xwin /usr/local/cargo/bin/
COPY --from=windows /usr/local/rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-pc-windows-msvc /usr/local/rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-pc-windows-msvc
