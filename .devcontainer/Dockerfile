FROM rust:latest

# Install Rust nightly and required components
RUN rustup default nightly && \
    rustup component add rust-src llvm-tools-preview && \
    rustup target add x86_64-unknown-none && \
    cargo install bootimage

# Install QEMU and testing tools
RUN apt-get update && apt-get install -y \
    qemu-system-x86 \
    python3 \
    python3-pip \
    python3-venv \
    xvfb \
    scrot \
    imagemagick \
    jq \
    socat \
    && rm -rf /var/lib/apt/lists/*

# Install Python testing dependencies
RUN pip3 install --break-system-packages pillow pynput imagehash

# Set up virtual display for headless GUI testing
ENV DISPLAY=:99

# Create workspace directory
WORKDIR /workspace
