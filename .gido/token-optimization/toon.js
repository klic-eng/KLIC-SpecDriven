// toon.js - Token Compression Library
// JSON 데이터를 압축된 toon 형식으로 변환

class ToonCompressor {
  constructor() {
    this.keyMap = {
      questions: 'q',
      question: 'Q',
      header: 'H',
      options: 'O',
      label: 'L',
      description: 'D',
      multiSelect: 'M',
      requirements: 'r',
      design: 'd',
      tasks: 't',
    };
  }

  compress(data) {
    if (typeof data === 'string') return data;
    if (Array.isArray(data)) return '[' + data.map(item => this.compress(item)).join(',') + ']';
    if (typeof data === 'object' && data !== null) {
      const parts = [];
      for (const [key, value] of Object.entries(data)) {
        const compressedKey = this.keyMap[key] || key;
        const compressedValue = this.compressValue(value);
        parts.push(`${compressedKey}:${compressedValue}`);
      }
      return '{' + parts.join(',') + '}';
    }
    return JSON.stringify(data);
  }

  compressValue(value) {
    if (value === true) return '1';
    if (value === false) return '0';
    if (value === null) return 'n';
    if (typeof value === 'string') return `"${value}"`;
    return this.compress(value);
  }
}

class ToonParser {
  constructor() {
    this.reverseKeyMap = {};
    for (const [long, short] of Object.entries(this.keyMap || {})) {
      this.reverseKeyMap[short] = long;
    }
  }

  parse(toonString) {
    // toon 형식을 JSON으로 파싱
    // 구현 생략 (역변환 로직)
    return JSON.parse(this.decompress(toonString));
  }

  decompress(str) {
    // toon → JSON 변환 로직
    return str; // TODO: 구현 필요
  }
}

module.exports = { ToonCompressor, ToonParser };
