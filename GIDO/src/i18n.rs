//! GIDO CLI 국제화 (i18n) 모듈
//!
//! 한국어 메시지 상수

/// 공통 메시지 상수
pub mod messages {
    /// 성공 메시지
    pub const SUCCESS: &str = "성공";
    pub const SUCCESS_CREATE: &str = "생성 완료";
    pub const SUCCESS_UPDATE: &str = "업데이트 완료";
    pub const SUCCESS_DELETE: &str = "삭제 완료";
    pub const SUCCESS_SAVE: &str = "저장 완료";
    pub const SUCCESS_LOAD: &str = "로드 완료";
    pub const SUCCESS_INSTALL: &str = "설치 완료";
    pub const SUCCESS_UNINSTALL: &str = "제거 완료";
    pub const SUCCESS_BUILD: &str = "빌드 완료";
    pub const SUCCESS_TEST: &str = "테스트 통과";
    pub const SUCCESS_VALIDATE: &str = "검증 완료";
    pub const SUCCESS_EXPORT: &str = "내보내기 완료";
    pub const SUCCESS_IMPORT: &str = "가져오기 완료";

    /// 에러 메시지
    pub const ERROR: &str = "오류";
    pub const ERROR_FAILED: &str = "실패";
    pub const ERROR_NOT_FOUND: &str = "찾을 수 없음";
    pub const ERROR_INVALID: &str = "잘못됨";
    pub const ERROR_MISSING: &str = "누락됨";
    pub const ERROR_PERMISSION: &str = "권한 거부";
    pub const ERROR_EXISTS: &str = "이미 존재함";
    pub const ERROR_IO: &str = "입출력 오류";
    pub const ERROR_PARSE: &str = "파싱 오류";
    pub const ERROR_NETWORK: &str = "네트워크 오류";
    pub const ERROR_TIMEOUT: &str = "시간 초과";
    pub const ERROR_CANCELLED: &str = "취소됨";
    pub const ERROR_UNKNOWN: &str = "알 수 없는 오류";

    /// 경고 메시지
    pub const WARNING: &str = "경고";
    pub const WARNING_DEPRECATED: &str = "사용되지 않음";
    pub const WARNING_EXPERIMENTAL: &str = "실험적 기능";
    pub const WARNING_RISK: &str = "위험";

    /// 정보 메시지
    pub const INFO: &str = "정보";
    pub const INFO_LOADING: &str = "로딩 중...";
    pub const INFO_SAVING: &str = "저장 중...";
    pub const INFO_PROCESSING: &str = "처리 중...";
    pub const INFO_WAITING: &str = "대기 중...";

    /// 동사
    pub const CREATE: &str = "생성";
    pub const UPDATE: &str = "업데이트";
    pub const DELETE: &str = "삭제";
    pub const READ: &str = "읽기";
    pub const WRITE: &str = "쓰기";
    pub const SEARCH: &str = "검색";
    pub const FIND: &str = "찾기";
    pub const LIST: &str = "목록";
    pub const SHOW: &str = "표시";
    pub const HIDE: &str = "숨기기";
    pub const RUN: &str = "실행";
    pub const STOP: &str = "중지";
    pub const START: &str = "시작";
    pub const EXIT: &str = "종료";
    pub const SKIP: &str = "건너뜀";
    pub const RETRY: &str = "재시도";
    pub const CANCEL: &str = "취소";
    pub const CONFIRM: &str = "확인";
    pub const BACK: &str = "뒤로";
    pub const NEXT: &str = "다음";
    pub const PREV: &str = "이전";

    /// 상태
    pub const PENDING: &str = "대기 중";
    pub const IN_PROGRESS: &str = "진행 중";
    pub const COMPLETED: &str = "완료";
    pub const FAILED: &str = "실패";
    pub const CANCELLED: &str = "취소됨";
    pub const SKIPPED: &str = "건너뜀";
    pub const ENABLED: &str = "활성화";
    pub const DISABLED: &str = "비활성화";
    pub const ACTIVE: &str = "활성";
    pub const INACTIVE: &str = "비활성";
    pub const ONLINE: &str = "온라인";
    pub const OFFLINE: &str = "오프라인";

    /// 수량
    pub const NONE: &str = "없음";
    pub const ONE: &str = "1개";
    pub const SOME: &str = "일부";
    pub const ALL: &str = "모두";
    pub const MULTIPLE: &str = "여러 개";

    /// 명사
    pub const FILE: &str = "파일";
    pub const DIRECTORY: &str = "디렉토리";
    pub const FOLDER: &str = "폴더";
    pub const PATH: &str = "경로";
    pub const URL: &str = "URL";
    pub const NAME: &str = "이름";
    pub const ID: &str = "ID";
    pub const TYPE: &str = "타입";
    pub const KIND: &str = "종류";
    pub const CATEGORY: &str = "카테고리";
    pub const TAG: &str = "태그";
    pub const LABEL: &str = "레이블";
    pub const VALUE: &str = "값";
    pub const KEY: &str = "키";
    pub const DATA: &str = "데이터";
    pub const CONTENT: &str = "내용";
    pub const BODY: &str = "본문";
    pub const HEADER: &str = "헤더";
    pub const FOOTER: &str = "푸터";
    pub const TITLE: &str = "제목";
    pub const DESCRIPTION: &str = "설명";
    pub const SUMMARY: &str = "요약";
    pub const DETAIL: &str = "상세";
    pub const NOTE: &str = "참고";
    pub const TIP: &str = "팁";
    pub const EXAMPLE: &str = "예시";
    pub const REFERENCE: &str = "참조";

    /// 시간
    pub const NOW: &str = "지금";
    pub const TODAY: &str = "오늘";
    pub const YESTERDAY: &str = "어제";
    pub const TOMORROW: &str = "내일";
    pub const SECOND: &str = "초";
    pub const MINUTE: &str = "분";
    pub const HOUR: &str = "시간";
    pub const DAY: &str = "일";
    pub const WEEK: &str = "주";
    pub const MONTH: &str = "월";
    pub const YEAR: &str = "년";

    /// 크기/단위
    pub const SIZE: &str = "크기";
    pub const LENGTH: &str = "길이";
    pub const COUNT: &str = "개수";
    pub const TOTAL: &str = "전체";
    pub const PERCENT: &str = "백분율";
    pub const BYTE: &str = "바이트";
    pub const KB: &str = "KB";
    pub const MB: &str = "MB";
    pub const GB: &str = "GB";
    pub const TB: &str = "TB";
}

/// 에러 메시지 포맷 매크로
#[macro_export]
macro_rules! err {
    ($msg:expr) => {
        format!("{} {}", $crate::i18n::messages::ERROR, $msg)
    };
    ($msg:expr, $($arg:tt)*) => {
        format!("{} {}", $crate::i18n::messages::ERROR, format!($msg, $($arg)*))
    };
}

/// 성공 메시지 포맷 매크로
#[macro_export]
macro_rules! success {
    ($msg:expr) => {
        format!("{} {}", $crate::i18n::messages::SUCCESS, $msg)
    };
    ($msg:expr, $($arg:tt)*) => {
        format!("{} {}", $crate::i18n::messages::SUCCESS, format!($msg, $($arg)*))
    };
}

/// 경고 메시지 포맷 매크로
#[macro_export]
macro_rules! warn {
    ($msg:expr) => {
        format!("{} {}", $crate::i18n::messages::WARNING, $msg)
    };
    ($msg:expr, $($arg:tt)*) => {
        format!("{} {}", $crate::i18n::messages::WARNING, format!($msg, $($arg)*))
    };
}

/// 정보 메시지 포맷 매크로
#[macro_export]
macro_rules! info {
    ($msg:expr) => {
        format!("{} {}", $crate::i18n::messages::INFO, $msg)
    };
    ($msg:expr, $($arg:tt)*) => {
        format!("{} {}", $crate::i18n::messages::INFO, format!($msg, $($arg)*))
    };
}

/// 조건부 한글 조사 선택 ('을' vs '를', '이' vs '가', etc.)
pub fn choose_josa(word: &str, josa_without_batchim: &str, josa_with_batchim: &str) -> String {
    // 마지막 문자가 받침(받침)이 있는지 확인
    let last_char = word.chars().last().unwrap_or(' ');
    let has_batchim = is_korean_batchim(last_char);

    if has_batchim {
        format!("{}{}", word, josa_with_batchim)
    } else {
        format!("{}{}", word, josa_without_batchim)
    }
}

/// 한글 문자에 받침이 있는지 확인
fn is_korean_batchim(c: char) -> bool {
    // 한글 유니 코드 범위: 가(0xAC00) ~ 힣(0xD7A3)
    if !('\u{AC00}'..='\u{D7A3}').contains(&c) {
        return false;
    }

    // 한글 코드 포인트 계산
    let code = c as u32 - 0xAC00;

    // 종성 (받침) 위치 추출
    let batchim = (code % 28) as u8;

    batchim != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choose_josa() {
        assert_eq!(choose_josa("파일", "을", "를"), "파일을");
        assert_eq!(choose_josa("디렉토리", "을", "를"), "디렉토리를");
        assert_eq!(choose_josa("스펙", "이", "가"), "스펙이");
        assert_eq!(choose_josa("요구사항", "이", "가"), "요구사항이");
    }

    #[test]
    fn test_is_korean_batchim() {
        // 받침 있는 경우
        assert!(is_korean_batchim('일')); // 받침 ㅁ (활용: 파일)
        assert!(is_korean_batchim('업')); // 받침 ㅂ (활용: 스펙)

        // 받침 없는 경우
        assert!(!is_korean_batchim('리')); // 받침 없음 (활용: 디렉토리)
        assert!(!is_korean_batchim('터')); // 받침 없음 (활용: 컴퓨터)
    }
}
