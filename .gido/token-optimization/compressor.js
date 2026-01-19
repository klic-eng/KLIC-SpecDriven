// compressor.js - JSON to toon 변환기

const { ToonCompressor } = require('./toon');

class Compressor {
  constructor(options = {}) {
    this.compressor = new ToonCompressor();
    this.options = {
      minSizeThreshold: options.minSizeThreshold || 500,
      ...options
    };
  }

  shouldCompress(data) {
    const jsonStr = JSON.stringify(data);
    const estimatedTokens = Math.ceil(jsonStr.length / 4);
    return estimatedTokens >= this.options.minSizeThreshold;
  }

  compressToon(data) {
    if (!this.shouldCompress(data)) {
      return data;
    }
    return this.compressor.compress(data);
  }

  // AskUserQuestion 도구용 압축
  compressAskUserQuestion(questionsData) {
    return this.compressToon(questionsData);
  }

  // 스펙 전송용 압축
  compressSpec(specData) {
    return this.compressToon(specData);
  }

  // 압축률 계산
  getCompressionRatio(original, compressed) {
    const originalSize = JSON.stringify(original).length;
    const compressedSize = compressed.length;
    return {
      original: originalSize,
      compressed: compressedSize,
      ratio: ((1 - compressedSize / originalSize) * 100).toFixed(1) + '%'
    };
  }
}

module.exports = { Compressor };
