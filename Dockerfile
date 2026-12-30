# syntax=docker/dockerfile:1.7

# ─── Frontend build stage ────────────────────────────────────────────────────
FROM node:22-bookworm AS frontend
WORKDIR /src
RUN npm install -g pnpm@11.5.2
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml .npmrc ./
RUN pnpm install --frozen-lockfile
COPY . .
RUN pnpm run build-only

# ─── Rust builder stage ──────────────────────────────────────────────────────
# Only linux/amd64 is built: prpr-avc only ships static FFmpeg libs for
# x86_64-unknown-linux-gnu.
FROM ubuntu:22.04 AS builder
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git build-essential pkg-config python3 cmake \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    libasound2-dev \
    libssl-dev \
    libvulkan1 \
    mesa-vulkan-drivers \
    libswresample-dev \
    libavfilter-dev \
    libavdevice-dev \
    zlib1g-dev \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
WORKDIR /src
RUN git clone --depth 1 --filter=blob:none --sparse \
    --branch render-lib \
    https://github.com/CMDBookDevelope/Phi-TKC-render-lib.git prpr-lib \
    && git -C prpr-lib sparse-checkout set "prpr-avc/static-lib/x86_64-unknown-linux-gnu"
ENV PRPR_AVC_LIBS=/src/prpr-lib/prpr-avc/static-lib
COPY . .
COPY --from=frontend /src/dist /src/dist
RUN cargo build --release --locked --manifest-path src-tauri/Cargo.toml

# ─── Runtime stage ───────────────────────────────────────────────────────────
FROM ubuntu:22.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libgtk-3-0 \
    libwebkit2gtk-4.1-0 \
    libayatana-appindicator3-1 \
    librsvg2-2 \
    libasound2 \
    libssl3 \
    libvulkan1 \
    mesa-vulkan-drivers \
    ffmpeg \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/src-tauri/target/release/Phi-TKC /usr/local/bin/Phi-TKC
COPY --from=builder /src/src-tauri/assets /usr/lib/ptkc-assets
WORKDIR /app
EXPOSE 6787
ENTRYPOINT ["/usr/local/bin/Phi-TKC"]
CMD ["--server", "--host", "0.0.0.0"]
