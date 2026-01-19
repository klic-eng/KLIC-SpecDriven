// parser.js - toon to JSON 파서

class Parser {
  parse(toonString) {
    // toon 형식을 객체로 파싱
    return this.toObject(toonString);
  }

  toObject(str) {
    // 간단한 파싱 (실제 구현 시 더 복잡해짐)
    try {
      // toon → JSON 변환
      let jsonStr = str
        .replace(/(\w+):/g, '"$1":')  // 키를 따옴표로 감싸기
        .replace(/'/g, '"');           // 작은따옴표를 큰따옴표로

      return JSON.parse(jsonStr);
    } catch (e) {
      console.error('toon 파싱 실패:', e);
      return null;
    }
  }

  // 불리언 복원
  restoreBoolean(value) {
    if (value === '1') return true;
    if (value === '0') return false;
    if (value === 'n') return null;
    return value;
  }
}

module.exports = { Parser };
