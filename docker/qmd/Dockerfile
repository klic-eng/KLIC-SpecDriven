# QMD with Korean Morphological Analysis Support
# QMD is a TypeScript/Node.js project - no Rust build needed

# Use Node.js LTS as base
FROM node:20-bullseye-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    build-essential \
    git \
    curl \
    ca-certificates \
    python3 \
    python3-pip \
    && rm -rf /var/lib/apt/lists/*

# Install Kiwi Python bindings for Korean morphological analysis
RUN pip3 install kiwipiepy

# Create app directory
WORKDIR /app

# Clone QMD repository
RUN git clone --depth 1 https://github.com/tobi/qmd.git . && \
    npm ci && \
    npm run build

# Create data directories
RUN mkdir -p /app/data /app/models

# Download Korean models for morphological analysis (optional fallback)
RUN wget -q -O /app/models/ko_model.bin \
    https://github.com/bab2min/kiwi/releases/download/v0.12.0/ko_model.bin || \
    echo "Model download failed - will use QMD's built-in tokenizer"

# Create non-root user
RUN useradd -m -u 1000 -s /bin/bash qmd && \
    chown -R qmd:qmd /app

# Switch to non-root user
USER qmd

# Set environment variables
ENV NODE_ENV=production
ENV QMD_DATA_DIR=/app/data
ENV QMD_MODEL_DIR=/app/models

# Expose QMD API port
EXPOSE 3719

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=40s --retries=3 \
    CMD curl -f http://localhost:3719/health || exit 1

# Run QMD server
ENTRYPOINT ["node", "dist/index.js"]
CMD ["serve", "--host", "0.0.0.0", "--port", "3719"]
