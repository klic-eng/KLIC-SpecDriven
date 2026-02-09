# QMD with LLM Support (llama.cpp) and Korean Morphological Analysis
# QMD: BM25 + Vector + LLM Reranking + MCP Server

FROM node:22-bookworm-slim

# Install comprehensive build dependencies
RUN apt-get update && apt-get install -y \
    build-essential \
    cmake \
    git \
    curl \
    ca-certificates \
    wget \
    python3 \
    python3-pip \
    ccache \
    unzip \
    && rm -rf /var/lib/apt/lists/*

# Ensure cmake is in PATH
ENV PATH="/usr/bin:/usr/local/bin:${PATH}"

# Install Kiwi Python bindings for Korean morphological analysis
# Using --break-system-packages for isolated Docker container
RUN pip3 install --break-system-packages kiwipiepy

# Create app directory
WORKDIR /app

# Clone QMD repository
RUN git clone --depth 1 https://github.com/tobi/qmd.git .

# Install bun for TypeScript runtime
RUN curl -fsSL https://bun.sh/install | bash
ENV BUN_INSTALL="/root/.bun"
ENV PATH="${BUN_INSTALL}/bin:${PATH}"

# Install QMD dependencies (including node-llama-cpp which compiles llama.cpp)
# Set Python for node-gyp native builds
ENV PYTHON=/usr/bin/python3
RUN bun install

# Create data directories
RUN mkdir -p /app/data /app/models

# Download Korean models (optional)
RUN wget -q -O /app/models/ko_model.bin \
    https://github.com/bab2min/kiwi/releases/download/v0.12.0/ko_model.bin || \
    echo "Model download failed - QMD has built-in tokenization"

# Keep root user for this isolated MCP container
# Set environment variables
ENV NODE_ENV=production
ENV QMD_DATA_DIR=/app/data
ENV QMD_MODEL_DIR=/app/models
ENV PATH="/root/.bun/bin:/app/node_modules/.bin:${PATH}"

# Create entrypoint script to keep container alive for docker exec
RUN echo '#!/bin/sh\n\
echo "QMD container ready. Use docker exec gido-qmd bun /app/src/qmd.ts <command>"\n\
echo "Available commands: mcp, index, vector, search, vsearch, rerank"\n\
# Keep container alive\n\
tail -f /dev/null\n\
' > /app/entrypoint.sh && chmod +x /app/entrypoint.sh

# Run entrypoint to keep container alive
ENTRYPOINT ["/app/entrypoint.sh"]
