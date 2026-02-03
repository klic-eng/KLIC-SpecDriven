# klic-nforu-v3

---
spec_id: "klic-nforu-v3"
version: "1.0.0"
title: "klic-nforu-v3"
status: draft
priority: high
created_at: "2026-01-26 21:29:42"
updated_at: "2026-01-26 21:29:42"
source: auto-reverse
confidence: 62.9%

# Requirements Table (Automation)
requirements:
  functional_requirements: # total: 843
    - { id: G-SFR-001, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-003, tier: Core, priority: MUST, status: pending }
    # ... and 840 more functional_requirements
  interface_requirements: # total: 1
    - { id: G-INR-001, tier: Core, priority: MUST, status: pending }
  data_requirements: # total: 200
    - { id: G-DAR-001, tier: Core, priority: MUST, status: pending }
    - { id: G-DAR-002, tier: Core, priority: MUST, status: pending }
    - { id: G-DAR-003, tier: Core, priority: MUST, status: pending }
    # ... and 197 more data_requirements
  security_requirements: # total: 53
    - { id: G-SER-001, tier: Core, priority: MUST, status: pending }
    - { id: G-SER-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SER-003, tier: Core, priority: MUST, status: pending }
    # ... and 50 more security_requirements
---

> ⚠️ **Draft Status**: 이 스펙은 자동 생성되었습니다. 리뷰 후 승인하세요.

## 1. 개요

### 1.1 배경

279개 소스 파일에서 역공학으로 자동 생성된 스펙입니다.

### 1.2 분석된 파일

- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/AltibaseClobStringTypeHandler.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/annotation/IncludedInfo.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComExcepHndlr.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComOthersExcepHndlr.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComponentChecker.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComTraceHandler.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java`
- ... and 259 more files

---

## 2. 기능 요구사항 (G-SFR-*)

🔵 **[G-SFR-001]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deploy`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deploy 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deploy`

🔵 **[G-SFR-002]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployLogin`

🔵 **[G-SFR-003]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployMain`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployMain 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployMain`

🔵 **[G-SFR-004]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployinsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployinsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployinsertPage`

🔵 **[G-SFR-005]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployUpdatePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployUpdatePage`

🔵 **[G-SFR-006]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployInsert`

🔵 **[G-SFR-007]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployDelete`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployDelete`

🔵 **[G-SFR-008]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDeployFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `insertDeployFile`

🔵 **[G-SFR-009]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDeployVer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `updateDeployVer`

🔵 **[G-SFR-010]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteDeployFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deleteDeployFile`

🔵 **[G-SFR-011]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileList`

🔵 **[G-SFR-012]** Core _(confidence: 70%)_

THE SYSTEM SHALL `setDeployDisposition`메서드  (입력: filename: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `setDeployDisposition`

🔵 **[G-SFR-013]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAcsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `selectAcsList`

🔵 **[G-SFR-014]** Core _(confidence: 60%)_

THE SYSTEM SHALL `modifyAcsPage`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 modifyAcsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `modifyAcsPage`

🔵 **[G-SFR-015]** Core _(confidence: 60%)_

THE SYSTEM SHALL `modifyAcsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `modifyAcsInfo`

🔵 **[G-SFR-016]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAllAcsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `insertAllAcsPage`

🔵 **[G-SFR-017]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAcsAllForm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `insertAcsAllForm`

🔵 **[G-SFR-018]** Core _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `xlsxToList`

🔵 **[G-SFR-019]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dwldAcsForm`메서드  (입력: paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `dwldAcsForm`

🔵 **[G-SFR-020]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMphLiselectAgreHistListst`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectMphLiselectAgreHistListst`

🔵 **[G-SFR-021]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAgreHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectAgreHistSmList`

🔵 **[G-SFR-022]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAgreHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectAgreHistSmListCount`

🔵 **[G-SFR-023]** Core _(confidence: 60%)_

THE SYSTEM SHALL `agreHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `agreHistExcelDown`

🔵 **[G-SFR-024]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `mberTypeCheck`

🔵 **[G-SFR-025]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAhHeaderInfo`메서드 를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAhHeaderInfo`

🔵 **[G-SFR-026]** Core _(confidence: 60%)_

THE SYSTEM SHALL `appleMainAction`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 appleMainAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleMainAction`

🔵 **[G-SFR-027]** Core _(confidence: 60%)_

THE SYSTEM SHALL `appleLoginPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 appleLoginPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleLoginPage`

🔵 **[G-SFR-028]** Core _(confidence: 60%)_

THE SYSTEM SHALL `appleSysLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleSysLogin`

🔵 **[G-SFR-029]** Core _(confidence: 60%)_

THE SYSTEM SHALL `appleLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleLogin`

🔵 **[G-SFR-030]** Core _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `logout`

🔵 **[G-SFR-031]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectTmplatView`

🔵 **[G-SFR-032]** Core _(confidence: 60%)_

THE SYSTEM SHALL `changeSysIdAccssYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `changeSysIdAccssYn`

🔵 **[G-SFR-033]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHmCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectHmCnt`

🔵 **[G-SFR-034]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMberCnt`

🔵 **[G-SFR-035]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectVisitCnt`

🔵 **[G-SFR-036]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTotalVisitCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectTotalVisitCnt`

🔵 **[G-SFR-037]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectConfmCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectConfmCnt`

🔵 **[G-SFR-038]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectVisitList`

🔵 **[G-SFR-039]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMenuList`

🔵 **[G-SFR-040]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMonthList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMonthList`

🔵 **[G-SFR-041]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectNttList`

🔵 **[G-SFR-042]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectNoticeInfo`

🔵 **[G-SFR-043]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertNttPage`

🔵 **[G-SFR-044]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertNotice`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertNotice`

🔵 **[G-SFR-045]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `deleteNoticeInfo`

🔵 **[G-SFR-046]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNoticePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `updateNoticePage`

🔵 **[G-SFR-047]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `updateNoticeInfo`

🔵 **[G-SFR-048]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMberAcces`메서드  (입력: mberInfo: Map<String,Object>, connectTy: String, sysId: String, request: HttpServletRequest)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertMberAcces`

🔵 **[G-SFR-049]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectbannerSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectbannerSysList`

🔵 **[G-SFR-050]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerList`

🔵 **[G-SFR-051]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerTab`

🔵 **[G-SFR-052]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertBannerPage`

🔵 **[G-SFR-053]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertBannerInfo`

🔵 **[G-SFR-054]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerInfo`

🔵 **[G-SFR-055]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerPage`

🔵 **[G-SFR-056]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerInfo`

🔵 **[G-SFR-057]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerOrdrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerOrdrPage`

🔵 **[G-SFR-058]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerOrdr`

🔵 **[G-SFR-059]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `deleteBannerInfo`

🔵 **[G-SFR-060]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerCnrsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerCnrsList`

🔵 **[G-SFR-061]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertCnrsBannerPage`

🔵 **[G-SFR-062]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertCnrsBannerInfo`

🔵 **[G-SFR-063]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBanInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBanInsttList`

🔵 **[G-SFR-064]** Core _(confidence: 60%)_

THE SYSTEM SHALL `bannerFileCopyFunction`메서드  (입력: paraFromFile: String, paraCopyFile: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `bannerFileCopyFunction`

🔵 **[G-SFR-065]** Core _(confidence: 60%)_

THE SYSTEM SHALL `bannerAdminChk`메서드  (입력: userInfo: Map<String, Object>, sysId: String, manageList: List<Map<String, Object>>, allAt: String)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `bannerAdminChk`

🔵 **[G-SFR-066]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerColl`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, sysId, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerColl`

🔵 **[G-SFR-067]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `selectBbsHistSmList`

🔵 **[G-SFR-068]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `selectBbsHist`

🔵 **[G-SFR-069]** Core _(confidence: 60%)_

THE SYSTEM SHALL `bbsHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `bbsHistExcelDown`

🔵 **[G-SFR-070]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsList`

🔵 **[G-SFR-071]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsView`

🔵 **[G-SFR-072]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsInfo`

🔵 **[G-SFR-073]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertBbsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `insertBbsPage`

🔵 **[G-SFR-074]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `insertBbsInfo`

🔵 **[G-SFR-075]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `updateBbsPage`

🔵 **[G-SFR-076]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `updateBbsInfo`

🔵 **[G-SFR-077]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `deleteBbsInfo`

🔵 **[G-SFR-078]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsAditManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsAditManage`

🔵 **[G-SFR-079]** Core _(confidence: 60%)_

THE SYSTEM SHALL `actionBbsAditInfo`메서드  (입력: action, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `actionBbsAditInfo`

🔵 **[G-SFR-080]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsAditList`메서드  (입력: model: ModelMap, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsAditList`

🔵 **[G-SFR-081]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupList`

🔵 **[G-SFR-082]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupSmList`

🔵 **[G-SFR-083]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupInfo`

🔵 **[G-SFR-084]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTotalBackupInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectTotalBackupInfo`

🔵 **[G-SFR-085]** Core _(confidence: 60%)_

THE SYSTEM SHALL `backup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `backup`

🔵 **[G-SFR-086]** Core _(confidence: 60%)_

THE SYSTEM SHALL `backupDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `backupDown`

🔵 **[G-SFR-087]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllList`

🔵 **[G-SFR-088]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllPage`

🔵 **[G-SFR-089]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllNmChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllNmChk`

🔵 **[G-SFR-090]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkll`

🔵 **[G-SFR-091]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllPage`

🔵 **[G-SFR-092]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkll`

🔵 **[G-SFR-093]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `deleteSkll`

🔵 **[G-SFR-094]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbList`

🔵 **[G-SFR-095]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbChk`

🔵 **[G-SFR-096]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllTbPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllTbPage`

🔵 **[G-SFR-097]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllTbPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllTbPage`

🔵 **[G-SFR-098]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllTb`

🔵 **[G-SFR-099]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllTb`

🔵 **[G-SFR-100]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `deleteSkllTb`

🔵 **[G-SFR-101]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbInfo`

🔵 **[G-SFR-102]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeList`

🔵 **[G-SFR-103]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeInfo`

🔵 **[G-SFR-104]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmncodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmncodePage`

🔵 **[G-SFR-105]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeExistYn`

🔵 **[G-SFR-106]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeNmExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeNmExistYn`

🔵 **[G-SFR-107]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmncodeInfo`

🔵 **[G-SFR-108]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmncodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmncodePage`

🔵 **[G-SFR-109]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmncodeInfo`

🔵 **[G-SFR-110]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `deleteCmmncodeInfo`

🔵 **[G-SFR-111]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeList`

🔵 **[G-SFR-112]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeInfo`

🔵 **[G-SFR-113]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmnDetailcodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmnDetailcodePage`

🔵 **[G-SFR-114]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeExistYn`

🔵 **[G-SFR-115]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeNmExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeNmExistYn`

🔵 **[G-SFR-116]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmnDetailcodeInfo`

🔵 **[G-SFR-117]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmnDetailcodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmnDetailcodePage`

🔵 **[G-SFR-118]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmnDetailcodeInfo`

🔵 **[G-SFR-119]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `deleteCmmnDetailcodeInfo`

🔵 **[G-SFR-120]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgSysList`

🔵 **[G-SFR-121]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgList`

🔵 **[G-SFR-122]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAllClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertAllClasHmpgPage`

🔵 **[G-SFR-123]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgInfo`

🔵 **[G-SFR-124]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgPage`

🔵 **[G-SFR-125]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgNmChk`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgNmChk`

🔵 **[G-SFR-126]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertClasHmpgPage`

🔵 **[G-SFR-127]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertClasHmpgInfo`

🔵 **[G-SFR-128]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAllClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertAllClasHmpgInfo`

🔵 **[G-SFR-129]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `downClasHmpgInfo`

🔵 **[G-SFR-130]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createClasHmpgWorkBook`메서드  (입력: commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> HSSFWorkbook

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `createClasHmpgWorkBook`

🔵 **[G-SFR-131]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createClasHmpgNttWorkBook`메서드  (입력: commonMap: CommonMap, filePath: String)를 통해 새 리소스를 생성해야 한다 -> HSSFWorkbook

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `createClasHmpgNttWorkBook`

🔵 **[G-SFR-132]** Core _(confidence: 60%)_

THE SYSTEM SHALL `clasFileCopy`메서드  (입력: inFileName: String, outFileName: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `clasFileCopy`

🔵 **[G-SFR-133]** Core _(confidence: 60%)_

THE SYSTEM SHALL `clasHmpgNullChk`메서드  (입력: paraValue: Object)를 통해 clasHmpgNullChk 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `clasHmpgNullChk`

🔵 **[G-SFR-134]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgYear`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgYear`

🔵 **[G-SFR-135]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgBaseInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgBaseInfo`

🔵 **[G-SFR-136]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgOperAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgOperAt`

🔵 **[G-SFR-137]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `deleteClasHmpgInfo`

🔵 **[G-SFR-138]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasAjaxList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasAjaxList`

🔵 **[G-SFR-139]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectTmplatView`

🔵 **[G-SFR-140]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClMberList`

🔵 **[G-SFR-141]** Core _(confidence: 60%)_

THE SYSTEM SHALL `updtClasMngrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updtClasMngrInfo`

🔵 **[G-SFR-142]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasSysList`

🔵 **[G-SFR-143]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasList`

🔵 **[G-SFR-144]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClasNmChk`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasNmChk`

🔵 **[G-SFR-145]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `insertClasInfo`

🔵 **[G-SFR-146]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTcherList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectTcherList`

🔵 **[G-SFR-147]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `updateClasInfo`

🔵 **[G-SFR-148]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `deleteClasInfo`

🔵 **[G-SFR-149]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, mberInfo: Map<String,Object>)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `insertClasHmpg`

🔵 **[G-SFR-150]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, type)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsList`

🔵 **[G-SFR-151]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsSmList`

🔵 **[G-SFR-152]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsSmListCount`

🔵 **[G-SFR-153]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectHistSmList`

🔵 **[G-SFR-154]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectHistSmListCount`

🔵 **[G-SFR-155]** Core _(confidence: 60%)_

THE SYSTEM SHALL `cntntsView`메서드  (입력: model: Model, paramMap: CommonMap, sysId, request: HttpServletRequest, response: HttpServletResponse)를 통해 cntntsView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsView`

🔵 **[G-SFR-156]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsInfo`

🔵 **[G-SFR-157]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCntntsPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `insertCntntsPage`

🔵 **[G-SFR-158]** Core _(confidence: 60%)_

THE SYSTEM SHALL `modifyCntntsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `modifyCntntsInfo`

🔵 **[G-SFR-159]** Core _(confidence: 60%)_

THE SYSTEM SHALL `cntntsHistInsert`메서드  (입력: commonService: CommonService, request: HttpServletRequest, commonMap: CommonMap, userInfo: Map<String, Object>, status: String)를 통해 cntntsHistInsert 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsHistInsert`

🔵 **[G-SFR-160]** Core _(confidence: 60%)_

THE SYSTEM SHALL `preview`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 preview 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `preview`

🔵 **[G-SFR-161]** Core _(confidence: 60%)_

THE SYSTEM SHALL `cntntsFileUrlCopyPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 cntntsFileUrlCopyPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsFileUrlCopyPage`

🔵 **[G-SFR-162]** Core _(confidence: 60%)_

THE SYSTEM SHALL `cntntsFileSchPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsFileSchPage`

🔵 **[G-SFR-163]** Core _(confidence: 60%)_

THE SYSTEM SHALL `cntntsHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsHistExcelDown`

🔵 **[G-SFR-164]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCsnstInfo`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `insertCsnstInfo`

🔵 **[G-SFR-165]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCsnstList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectCsnstList`

🔵 **[G-SFR-166]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCsnstSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectCsnstSmList`

🔵 **[G-SFR-167]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectOpinionList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectOpinionList`

🔵 **[G-SFR-168]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietSysList`

🔵 **[G-SFR-169]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietManage`

🔵 **[G-SFR-170]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dietInsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 dietInsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `dietInsertPage`

🔵 **[G-SFR-171]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `insertDietInfo`

🔵 **[G-SFR-172]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietInfo`

🔵 **[G-SFR-173]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietInfo`

🔵 **[G-SFR-174]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dietTyUpdatePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 dietTyUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `dietTyUpdatePage`

🔵 **[G-SFR-175]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDietTyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `insertDietTyInfo`

🔵 **[G-SFR-176]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDietTyOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietTyOrdr`

🔵 **[G-SFR-177]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDietTyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietTyInfo`

🔵 **[G-SFR-178]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `deleteDietInfo`

🔵 **[G-SFR-179]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteDietAllInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `deleteDietAllInfo`

🔵 **[G-SFR-180]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietList`

🔵 **[G-SFR-181]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dataConfirmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 dataConfirmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - method `dataConfirmList`

🔵 **[G-SFR-182]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domainList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domainList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domainList`

🔵 **[G-SFR-183]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnInsert`

🔵 **[G-SFR-184]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnView`

🔵 **[G-SFR-185]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnInsertAjax`

🔵 **[G-SFR-186]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnDelAjax`

🔵 **[G-SFR-187]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnEngAbrvAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnEngAbrvAjax`

🔵 **[G-SFR-188]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnNmAjax`

🔵 **[G-SFR-189]** Core _(confidence: 60%)_

THE SYSTEM SHALL `snwdList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 snwdList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdList`

🔵 **[G-SFR-190]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnInsert`

🔵 **[G-SFR-191]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnView`

🔵 **[G-SFR-192]** Core _(confidence: 60%)_

THE SYSTEM SHALL `snwdNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdNmAjax`

🔵 **[G-SFR-193]** Core _(confidence: 60%)_

THE SYSTEM SHALL `snwdEngNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdEngNmAjax`

🔵 **[G-SFR-194]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWordList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `selectWordList`

🔵 **[G-SFR-195]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnInsertAjax`

🔵 **[G-SFR-196]** Core _(confidence: 60%)_

THE SYSTEM SHALL `snwdDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdDelAjax`

🔵 **[G-SFR-197]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 stdCodeList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeList`

🔵 **[G-SFR-198]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 stdCodeInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeInsert`

🔵 **[G-SFR-199]** Core _(confidence: 60%)_

THE SYSTEM SHALL `tbStdCodeView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 tbStdCodeView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `tbStdCodeView`

🔵 **[G-SFR-200]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeInsertAjax`

🔵 **[G-SFR-201]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeDelAjax`

🔵 **[G-SFR-202]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeEngAbrvAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeEngAbrvAjax`

🔵 **[G-SFR-203]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTableList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `selectTableList`

🔵 **[G-SFR-204]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTableInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `selectTableInfo`

🔵 **[G-SFR-205]** Core _(confidence: 60%)_

THE SYSTEM SHALL `codeViewPopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 codeViewPopup 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `codeViewPopup`

🔵 **[G-SFR-206]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaSysList`

🔵 **[G-SFR-207]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaList`

🔵 **[G-SFR-208]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaInfo`

🔵 **[G-SFR-209]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDtaPage`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `updateDtaPage`

🔵 **[G-SFR-210]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDtaPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `insertDtaPage`

🔵 **[G-SFR-211]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `insertDtaInfo`

🔵 **[G-SFR-212]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `updateDtaInfo`

🔵 **[G-SFR-213]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `deleteDtaInfo`

🔵 **[G-SFR-214]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMGroupList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMGroupList`

🔵 **[G-SFR-215]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupSmList`

🔵 **[G-SFR-216]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupSmListCount`

🔵 **[G-SFR-217]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertGroupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertGroupPage`

🔵 **[G-SFR-218]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMGroupInfo`

🔵 **[G-SFR-219]** Core _(confidence: 60%)_

THE SYSTEM SHALL `groupJoinPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 groupJoinPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `groupJoinPage`

🔵 **[G-SFR-220]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMberGrplist`

🔵 **[G-SFR-221]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNGrpMberlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectNGrpMberlist`

🔵 **[G-SFR-222]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMberGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertMberGrpInfo`

🔵 **[G-SFR-223]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `deleteMberGrpInfo`

🔵 **[G-SFR-224]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupNmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupNmInfo`

🔵 **[G-SFR-225]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertGroupInfo`

🔵 **[G-SFR-226]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `updateGroupInfo`

🔵 **[G-SFR-227]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `deleteGroupInfo`

🔵 **[G-SFR-228]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtSmList`

🔵 **[G-SFR-229]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtList`

🔵 **[G-SFR-230]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtSmListCount`

🔵 **[G-SFR-231]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtInfo`

🔵 **[G-SFR-232]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtView`

🔵 **[G-SFR-233]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertGrtPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `insertGrtPage`

🔵 **[G-SFR-234]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `insertGrtInfo`

🔵 **[G-SFR-235]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateGrtPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `updateGrtPage`

🔵 **[G-SFR-236]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `updateGrtInfo`

🔵 **[G-SFR-237]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `deleteGrtInfo`

🔵 **[G-SFR-238]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteGrtFile`메서드  (입력: commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `deleteGrtFile`

🔵 **[G-SFR-239]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectTmplatView`

🔵 **[G-SFR-240]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcmList`

🔵 **[G-SFR-241]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcmListPagingCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcmListPagingCount`

🔵 **[G-SFR-242]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVotePage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `insertVotePage`

🔵 **[G-SFR-243]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `insertHpcm`

🔵 **[G-SFR-244]** Core _(confidence: 60%)_

THE SYSTEM SHALL `infoHpcmPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 infoHpcmPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `infoHpcmPage`

🔵 **[G-SFR-245]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHpcmPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `updateHpcmPage`

🔵 **[G-SFR-246]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `updateHpcm`

🔵 **[G-SFR-247]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `deleteHpcm`

🔵 **[G-SFR-248]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap, hpcmSn)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcm`

🔵 **[G-SFR-249]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCommonHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap, hpcmSn)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectCommonHpcm`

🔵 **[G-SFR-250]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHmpgInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `selectHmpgInfo`

🔵 **[G-SFR-251]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertHmpgInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `insertHmpgInfoPage`

🔵 **[G-SFR-252]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `insertHmpgInfo`

🔵 **[G-SFR-253]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `updateHmpgInfoPage`

🔵 **[G-SFR-254]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `updateHmpgInfo`

🔵 **[G-SFR-255]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `deleteHmpgInfo`

🔵 **[G-SFR-256]** Core _(confidence: 60%)_

THE SYSTEM SHALL `histMain`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest)를 통해 histMain 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `histMain`

🔵 **[G-SFR-257]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistSmList`

🔵 **[G-SFR-258]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistSmListCount`

🔵 **[G-SFR-259]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHistList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model, sysId)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistList`

🔵 **[G-SFR-260]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `insertHistInfo`

🔵 **[G-SFR-261]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `updateHistInfo`

🔵 **[G-SFR-262]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `deleteHistInfo`

🔵 **[G-SFR-263]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttList`

🔵 **[G-SFR-264]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttListCount`

🔵 **[G-SFR-265]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttInfo`

🔵 **[G-SFR-266]** Core _(confidence: 60%)_

THE SYSTEM SHALL `beforeInsertInstt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 beforeInsertInstt 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `beforeInsertInstt`

🔵 **[G-SFR-267]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttInfoChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttInfoChk`

🔵 **[G-SFR-268]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `insertInsttInfo`

🔵 **[G-SFR-269]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `updateInsttInfo`

🔵 **[G-SFR-270]** Core _(confidence: 60%)_

THE SYSTEM SHALL `viewInsttUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 viewInsttUpdate 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `viewInsttUpdate`

🔵 **[G-SFR-271]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `deleteInsttInfo`

🔵 **[G-SFR-272]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `selectCpyrhtSysList`

🔵 **[G-SFR-273]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `selectCpyrhtList`

🔵 **[G-SFR-274]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `updateCpyrhtInfo`

🔵 **[G-SFR-275]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `insertCpyrhtInfo`

🔵 **[G-SFR-276]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `deleteCpyrhtInfo`

🔵 **[G-SFR-277]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlSysList`

🔵 **[G-SFR-278]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlInfo`

🔵 **[G-SFR-279]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlInfoPage`

🔵 **[G-SFR-280]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlCount`

🔵 **[G-SFR-281]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlInfo`

🔵 **[G-SFR-282]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateProvdInfo`

🔵 **[G-SFR-283]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteProvdInfo`

🔵 **[G-SFR-284]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertProvdInfo`

🔵 **[G-SFR-285]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateCnsgnSnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateCnsgnSnInfo`

🔵 **[G-SFR-286]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCnsgnSnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertCnsgnSnInfo`

🔵 **[G-SFR-287]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteCnsgnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteCnsgnInfo`

🔵 **[G-SFR-288]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateDeptInfo`

🔵 **[G-SFR-289]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertDeptInfo`

🔵 **[G-SFR-290]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteIndvdlDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteIndvdlDeptInfo`

🔵 **[G-SFR-291]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateIndvdlFileInfo`

🔵 **[G-SFR-292]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlFileInfo`

🔵 **[G-SFR-293]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteIndvdlFileInfo`

🔵 **[G-SFR-294]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateIndvdlInfo`

🔵 **[G-SFR-295]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteAllIndvdlInfo`

🔵 **[G-SFR-296]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperSysList`

🔵 **[G-SFR-297]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperInfo`

🔵 **[G-SFR-298]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertvidoperInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertvidoperInfoPage`

🔵 **[G-SFR-299]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperCount`

🔵 **[G-SFR-300]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperInfo`

🔵 **[G-SFR-301]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperInfo`

🔵 **[G-SFR-302]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperInstlInfo`

🔵 **[G-SFR-303]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperInstlInfo`

🔵 **[G-SFR-304]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteVidoperInstlInfo`

🔵 **[G-SFR-305]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperCstdyInfo`

🔵 **[G-SFR-306]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperCstdyInfo`

🔵 **[G-SFR-307]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteVidoperCstdyInfo`

🔵 **[G-SFR-308]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteAllVidoperInfo`

🔵 **[G-SFR-309]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareList`

🔵 **[G-SFR-310]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobSmList`

🔵 **[G-SFR-311]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobSmListCount`

🔵 **[G-SFR-312]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareView`

🔵 **[G-SFR-313]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobTypePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobTypePage`

🔵 **[G-SFR-314]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateJobType`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobType`

🔵 **[G-SFR-315]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectSchulSymbolTmplatView`

🔵 **[G-SFR-316]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareInfo`

🔵 **[G-SFR-317]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareOrder`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareOrder`

🔵 **[G-SFR-318]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobShareInfo`

🔵 **[G-SFR-319]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertJobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobChrgInfo`

🔵 **[G-SFR-320]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateJobOfcpsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobOfcpsInfo`

🔵 **[G-SFR-321]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateJobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobChrgInfo`

🔵 **[G-SFR-322]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateJobShareOrder`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobShareOrder`

🔵 **[G-SFR-323]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateJobChrgOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobChrgOrdr`

🔵 **[G-SFR-324]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deletejobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `deletejobChrgInfo`

🔵 **[G-SFR-325]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `deleteJobShareInfo`

🔵 **[G-SFR-326]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAllJobSharePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertAllJobSharePage`

🔵 **[G-SFR-327]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertJobShareAll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobShareAll`

🔵 **[G-SFR-328]** Core _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `xlsxToList`

🔵 **[G-SFR-329]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationSmList`

🔵 **[G-SFR-330]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationList`

🔵 **[G-SFR-331]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationSmListCount`

🔵 **[G-SFR-332]** Core _(confidence: 60%)_

THE SYSTEM SHALL `locationMapView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, sysID)를 통해 locationMapView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `locationMapView`

🔵 **[G-SFR-333]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationInfo`

🔵 **[G-SFR-334]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertLocationPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `insertLocationPage`

🔵 **[G-SFR-335]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `insertLocation`

🔵 **[G-SFR-336]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateLocationPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `updateLocationPage`

🔵 **[G-SFR-337]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `updateLocation`

🔵 **[G-SFR-338]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `deleteLocation`

🔵 **[G-SFR-339]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHistSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHistSysList`

🔵 **[G-SFR-340]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHistSysListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHistSysListCount`

🔵 **[G-SFR-341]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHist`

🔵 **[G-SFR-342]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `mberHistExcelDown`

🔵 **[G-SFR-343]** Core _(confidence: 60%)_

THE SYSTEM SHALL `typeCheck`메서드  (입력: type: String)를 통해 typeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `typeCheck`

🔵 **[G-SFR-344]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `mberTypeCheck`

🔵 **[G-SFR-345]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhList`

🔵 **[G-SFR-346]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhHeaderInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhHeaderInfo`

🔵 **[G-SFR-347]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhSmList`

🔵 **[G-SFR-348]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhSmListCount`

🔵 **[G-SFR-349]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhUpdateList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhUpdateList`

🔵 **[G-SFR-350]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMhInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhInfo`

🔵 **[G-SFR-351]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `updateMenuRecovryInfo`

🔵 **[G-SFR-352]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteMenuRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `deleteMenuRecovryInfo`

🔵 **[G-SFR-353]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `menuHistExcelDown`

🔵 **[G-SFR-354]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `mberTypeCheck`

🔵 **[G-SFR-355]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberSysList`

🔵 **[G-SFR-356]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberTab`

🔵 **[G-SFR-357]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMasterMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMasterMberList`

🔵 **[G-SFR-358]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberList`

🔵 **[G-SFR-359]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAllMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAllMberList`

🔵 **[G-SFR-360]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberInstt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberInstt`

🔵 **[G-SFR-361]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberBaseInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberBaseInfo`

🔵 **[G-SFR-362]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberInfo`

🔵 **[G-SFR-363]** Core _(confidence: 60%)_

THE SYSTEM SHALL `loginCntReset`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `loginCntReset`

🔵 **[G-SFR-364]** Core _(confidence: 60%)_

THE SYSTEM SHALL `secsnMberInfo`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `secsnMberInfo`

🔵 **[G-SFR-365]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberInfo`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `deleteMberInfo`

🔵 **[G-SFR-366]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMberAjaxInfoToCK`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberAjaxInfoToCK`

🔵 **[G-SFR-367]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMberAjaxInfo`메서드  (입력: updateType, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberAjaxInfo`

🔵 **[G-SFR-368]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberConfmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 mberConfmInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `mberConfmInfo`

🔵 **[G-SFR-369]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMberConfm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberConfm`

🔵 **[G-SFR-370]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCreateMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `insertCreateMberPage`

🔵 **[G-SFR-371]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCreateMberInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `insertCreateMberInfo`

🔵 **[G-SFR-372]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, paramMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuList`

🔵 **[G-SFR-373]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuView`메서드  (입력: request: HttpServletRequest, model: Model, paramMap: CommonMap)를 통해 menuView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `menuView`

🔵 **[G-SFR-374]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuSortOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuSortOrdr`

🔵 **[G-SFR-375]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuPreInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuPreInfo`

🔵 **[G-SFR-376]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteMenuInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `deleteMenuInfo`

🔵 **[G-SFR-377]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMenuPage`메서드  (입력: commonMap: CommonMap, model: Model, response: HttpServletResponse)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `insertMenuPage`

🔵 **[G-SFR-378]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMenuInfo`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, request: HttpServletRequest)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `insertMenuInfo`

🔵 **[G-SFR-379]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuPage`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuPage`

🔵 **[G-SFR-380]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuInfoAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuInfoAjax`

🔵 **[G-SFR-381]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuListAjax`

🔵 **[G-SFR-382]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgMenu`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateHmpgMenu`

🔵 **[G-SFR-383]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuDetail`메서드  (입력: selectType, model: Model, response: HttpServletResponse, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuDetail`

🔵 **[G-SFR-384]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuAccess`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `menuAccess`

🔵 **[G-SFR-385]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMphList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphList`

🔵 **[G-SFR-386]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMphSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphSmList`

🔵 **[G-SFR-387]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMphSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphSmListCount`

🔵 **[G-SFR-388]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mphHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `mphHistExcelDown`

🔵 **[G-SFR-389]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `mberTypeCheck`

🔵 **[G-SFR-390]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNahList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttAnHistController.java` - method `selectNahList`

🔵 **[G-SFR-391]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNhList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhList`

🔵 **[G-SFR-392]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNhSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhSmList`

🔵 **[G-SFR-393]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNhSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhSmListCount`

🔵 **[G-SFR-394]** Core _(confidence: 60%)_

THE SYSTEM SHALL `nhNttHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `nhNttHistExcelDown`

🔵 **[G-SFR-395]** Core _(confidence: 60%)_

THE SYSTEM SHALL `typeCheck`메서드  (입력: type: String)를 통해 typeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `typeCheck`

🔵 **[G-SFR-396]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttTotalSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectNttTotalSmList`

🔵 **[G-SFR-397]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttTotalList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectNttTotalList`

🔵 **[G-SFR-398]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMovePopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectMovePopup`

🔵 **[G-SFR-399]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMoveList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectMoveList`

🔵 **[G-SFR-400]** Core _(confidence: 60%)_

THE SYSTEM SHALL `nttsHideUpdatePage`메서드  (입력: response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 nttsHideUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `nttsHideUpdatePage`

🔵 **[G-SFR-401]** Core _(confidence: 60%)_

THE SYSTEM SHALL `nttsHideUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `nttsHideUpdate`

🔵 **[G-SFR-402]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttDtrnPage`메서드  (입력: response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `updateNttDtrnPage`

🔵 **[G-SFR-403]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deletenttTotalInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `deletenttTotalInfo`

🔵 **[G-SFR-404]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectExcelFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectExcelFileList`

🔵 **[G-SFR-405]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileCopy`메서드  (입력: inFileName: String, outFileName: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `fileCopy`

🔵 **[G-SFR-406]** Core _(confidence: 60%)_

THE SYSTEM SHALL `tarFile_OldFolderDel`메서드 를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `tarFile_OldFolderDel`

🔵 **[G-SFR-407]** Core _(confidence: 60%)_

THE SYSTEM SHALL `subDirListDel`메서드  (입력: path: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `subDirListDel`

🔵 **[G-SFR-408]** Core _(confidence: 60%)_

THE SYSTEM SHALL `chageBbsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `chageBbsList`

🔵 **[G-SFR-409]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectHmpgPrmotList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectHmpgPrmotList`

🔵 **[G-SFR-410]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPrmotList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectPrmotList`

🔵 **[G-SFR-411]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPhHeaderInfo`메서드 를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectPhHeaderInfo`

🔵 **[G-SFR-412]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePrmotInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updatePrmotInfo`

🔵 **[G-SFR-413]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateAllPrmotInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updateAllPrmotInfo`

🔵 **[G-SFR-414]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePrmotRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updatePrmotRecovryInfo`

🔵 **[G-SFR-415]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupSysList`

🔵 **[G-SFR-416]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupList`

🔵 **[G-SFR-417]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupTab`

🔵 **[G-SFR-418]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertPopupPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertPopupPage`

🔵 **[G-SFR-419]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertPopupInfo`

🔵 **[G-SFR-420]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupInfo`

🔵 **[G-SFR-421]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupPage`

🔵 **[G-SFR-422]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupInfo`

🔵 **[G-SFR-423]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupOrdrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupOrdrPage`

🔵 **[G-SFR-424]** Core _(confidence: 60%)_

THE SYSTEM SHALL `updtPopCallPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 updtPopCallPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updtPopCallPage`

🔵 **[G-SFR-425]** Core _(confidence: 60%)_

THE SYSTEM SHALL `updtPopCallInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updtPopCallInfo`

🔵 **[G-SFR-426]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupOrdr`

🔵 **[G-SFR-427]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deletePopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `deletePopupInfo`

🔵 **[G-SFR-428]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupCnrsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupCnrsList`

🔵 **[G-SFR-429]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsPopupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertCnrsPopupPage`

🔵 **[G-SFR-430]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertCnrsPopupInfo`

🔵 **[G-SFR-431]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPopInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopInsttList`

🔵 **[G-SFR-432]** Core _(confidence: 60%)_

THE SYSTEM SHALL `popupFileCopyFunction`메서드  (입력: paraFromFile: String, paraCopyFile: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `popupFileCopyFunction`

🔵 **[G-SFR-433]** Core _(confidence: 60%)_

THE SYSTEM SHALL `popupAdminChk`메서드  (입력: userInfo: Map<String, Object>, sysId: String, manageList: List<Map<String, Object>>, allAt: String)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `popupAdminChk`

🔵 **[G-SFR-434]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnMainList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnMainList`

🔵 **[G-SFR-435]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSmMainList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSmMainList`

🔵 **[G-SFR-436]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSmListCount`

🔵 **[G-SFR-437]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnHmpgList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnHmpgList`

🔵 **[G-SFR-438]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertPresnatnPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, type)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `insertPresnatnPage`

🔵 **[G-SFR-439]** Core _(confidence: 60%)_

THE SYSTEM SHALL `typePresnatnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `typePresnatnInfo`

🔵 **[G-SFR-440]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSrchPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSrchPage`

🔵 **[G-SFR-441]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSrchList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSrchList`

🔵 **[G-SFR-442]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deletePresnatnResultList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `deletePresnatnResultList`

🔵 **[G-SFR-443]** Core _(confidence: 60%)_

THE SYSTEM SHALL `presnatnResultViewPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 presnatnResultViewPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `presnatnResultViewPage`

🔵 **[G-SFR-444]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dwldPresnatnInfoToExcel`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `dwldPresnatnInfoToExcel`

🔵 **[G-SFR-445]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelToList`메서드  (입력: response: HttpServletResponse, filePath: String, inqireCnt: int, presnatnCnt: int)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `excelToList`

🔵 **[G-SFR-446]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeSysList`

🔵 **[G-SFR-447]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeList`

🔵 **[G-SFR-448]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQrCodePage`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `insertQrCodePage`

🔵 **[G-SFR-449]** Core _(confidence: 60%)_

THE SYSTEM SHALL `modifyQrCodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `modifyQrCodeInfo`

🔵 **[G-SFR-450]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeInfo`

🔵 **[G-SFR-451]** Core _(confidence: 60%)_

THE SYSTEM SHALL `makeQrCode`메서드  (입력: commonMap: CommonMap)를 통해 makeQrCode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `makeQrCode`

🔵 **[G-SFR-452]** Core _(confidence: 60%)_

THE SYSTEM SHALL `list`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 list 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `list`

🔵 **[G-SFR-453]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insert`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `insert`

🔵 **[G-SFR-454]** Core _(confidence: 60%)_

THE SYSTEM SHALL `modify`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 modify 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `modify`

🔵 **[G-SFR-455]** Core _(confidence: 70%)_

THE SYSTEM SHALL `delete`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `delete`

🔵 **[G-SFR-456]** Core _(confidence: 60%)_

THE SYSTEM SHALL `view`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 view 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `view`

🔵 **[G-SFR-457]** Core _(confidence: 60%)_

THE SYSTEM SHALL `userList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 userList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `userList`

🔵 **[G-SFR-458]** Core _(confidence: 60%)_

THE SYSTEM SHALL `userView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 userView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `userView`

🔵 **[G-SFR-459]** Core _(confidence: 60%)_

THE SYSTEM SHALL `result`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 result 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `result`

🔵 **[G-SFR-460]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resultList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resultList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultList`

🔵 **[G-SFR-461]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resultView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resultView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultView`

🔵 **[G-SFR-462]** Core _(confidence: 60%)_

THE SYSTEM SHALL `main`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, session: HttpSession)를 통해 main 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `main`

🔵 **[G-SFR-463]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resultExcel`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultExcel`

🔵 **[G-SFR-464]** Core _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `logout`

🔵 **[G-SFR-465]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQestnrList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQestnrList`

🔵 **[G-SFR-466]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQestnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQestnrPage`

🔵 **[G-SFR-467]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQestnrInfo`

🔵 **[G-SFR-468]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQesitmInfo`

🔵 **[G-SFR-469]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQestnrInfo`

🔵 **[G-SFR-470]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQestnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQestnrPage`

🔵 **[G-SFR-471]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQiemList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQiemList`

🔵 **[G-SFR-472]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQesitmInfo`

🔵 **[G-SFR-473]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQiemInfo`

🔵 **[G-SFR-474]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQestnrInfo`

🔵 **[G-SFR-475]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQiemInfo`

🔵 **[G-SFR-476]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteQesitmInfo`

🔵 **[G-SFR-477]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSingleQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteSingleQiemInfo`

🔵 **[G-SFR-478]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteQestnrInfo`

🔵 **[G-SFR-479]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrSysList`

🔵 **[G-SFR-480]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrList`

🔵 **[G-SFR-481]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQustnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `insertQustnrPage`

🔵 **[G-SFR-482]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `insertQustnrInfo`

🔵 **[G-SFR-483]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `deleteQustnrInfo`

🔵 **[G-SFR-484]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `updateQustnrInfo`

🔵 **[G-SFR-485]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrInfo`

🔵 **[G-SFR-486]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQustnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `updateQustnrPage`

🔵 **[G-SFR-487]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQetcList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQetcList`

🔵 **[G-SFR-488]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickList`메서드  (입력: model: ModelMap, request: HttpServletRequest, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickList`

🔵 **[G-SFR-489]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickSmList`메서드  (입력: model: ModelMap, request: HttpServletRequest, commonMap: CommonMap, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickSmList`

🔵 **[G-SFR-490]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `insertQuickInfo`

🔵 **[G-SFR-491]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `updateQuickInfo`

🔵 **[G-SFR-492]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickSrchCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickSrchCount`

🔵 **[G-SFR-493]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQuickOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `updateQuickOrdr`

🔵 **[G-SFR-494]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectReplaceQuickList`메서드  (입력: model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectReplaceQuickList`

🔵 **[G-SFR-495]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `deleteQuickInfo`

🔵 **[G-SFR-496]** Core _(confidence: 60%)_

THE SYSTEM SHALL `main`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 main 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `main`

🔵 **[G-SFR-497]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectReqstSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `selectReqstSmList`

🔵 **[G-SFR-498]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectReqstSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `selectReqstSmListCount`

🔵 **[G-SFR-499]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `insertPage`

🔵 **[G-SFR-500]** Core _(confidence: 60%)_

THE SYSTEM SHALL `viewPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 viewPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `viewPage`

🔵 **[G-SFR-501]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `updatePage`

🔵 **[G-SFR-502]** Core _(confidence: 60%)_

THE SYSTEM SHALL `reqstModify`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `reqstModify`

🔵 **[G-SFR-503]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertReqstMberInfo`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `insertReqstMberInfo`

🔵 **[G-SFR-504]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteReqstMberInfo`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `deleteReqstMberInfo`

🔵 **[G-SFR-505]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberModify`메서드  (입력: model: Model, paramMap: CommonMap, response: HttpServletResponse, sysId, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `mberModify`

🔵 **[G-SFR-506]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateReqstConfm`메서드  (입력: paramMap: CommonMap, response: HttpServletResponse, request: HttpServletRequest, act)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `updateReqstConfm`

🔵 **[G-SFR-507]** Core _(confidence: 60%)_

THE SYSTEM SHALL `sttusPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 sttusPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `sttusPage`

🔵 **[G-SFR-508]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchdulSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchdulSysList`

🔵 **[G-SFR-509]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchdulManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchdulManage`

🔵 **[G-SFR-510]** Core _(confidence: 60%)_

THE SYSTEM SHALL `schdulInsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulInsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `schdulInsertPage`

🔵 **[G-SFR-511]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchudulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchudulInfo`

🔵 **[G-SFR-512]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `insertSchdulInfo`

🔵 **[G-SFR-513]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `updateSchdulInfo`

🔵 **[G-SFR-514]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `deleteSchdulInfo`

🔵 **[G-SFR-515]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchduList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchduList`

🔵 **[G-SFR-516]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMainSchduList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectMainSchduList`

🔵 **[G-SFR-517]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDataManageSysList`메서드  (입력: type, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDataManageSysList`

🔵 **[G-SFR-518]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDataManageList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDataManageList`

🔵 **[G-SFR-519]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `updateRecovryInfo`

🔵 **[G-SFR-520]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDatamanageInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDatamanageInfo`

🔵 **[G-SFR-521]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSmSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSmSysList`

🔵 **[G-SFR-522]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysList`

🔵 **[G-SFR-523]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSysInfo`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysInfo`

🔵 **[G-SFR-524]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSysPage`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysPage`

🔵 **[G-SFR-525]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSysInfoPage`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysInfoPage`

🔵 **[G-SFR-526]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSysIdDup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysIdDup`

🔵 **[G-SFR-527]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysInfo`

🔵 **[G-SFR-528]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysDomainInfo`

🔵 **[G-SFR-529]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysDomainInfo`

🔵 **[G-SFR-530]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteSysDomainInfo`

🔵 **[G-SFR-531]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysInfo`

🔵 **[G-SFR-532]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSysTmplat`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysTmplat`

🔵 **[G-SFR-533]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteSysInfo`

🔵 **[G-SFR-534]** Core _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFilesCntsChg`메서드  (입력: fromFileName: File, copyFileName: File, tempID: String, sysId: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `copyDirectoryFilesCntsChg`

🔵 **[G-SFR-535]** Core _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFiles`메서드  (입력: fromFileName: File, copyFileName: File)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `copyDirectoryFiles`

🔵 **[G-SFR-536]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileRoleBack`메서드  (입력: sysId: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `fileRoleBack`

🔵 **[G-SFR-537]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteFiles`메서드  (입력: fileNM: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteFiles`

🔵 **[G-SFR-538]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSystemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSystemInfoController.java` - method `selectSystemInfo`

🔵 **[G-SFR-539]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongList`

🔵 **[G-SFR-540]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongSmList`

🔵 **[G-SFR-541]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongSmListCount`

🔵 **[G-SFR-542]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongInfo`

🔵 **[G-SFR-543]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongView`

🔵 **[G-SFR-544]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `insertSchulSongPage`

🔵 **[G-SFR-545]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `insertSchulSong`

🔵 **[G-SFR-546]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `updateSchulSongPage`

🔵 **[G-SFR-547]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `updateSchulSong`

🔵 **[G-SFR-548]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `deleteSchulSong`

🔵 **[G-SFR-549]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSongFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `deleteSchulSongFile`

🔵 **[G-SFR-550]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolList`

🔵 **[G-SFR-551]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolSmList`

🔵 **[G-SFR-552]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolSmListCount`

🔵 **[G-SFR-553]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolInfo`

🔵 **[G-SFR-554]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSongSymbolInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSongSymbolInfo`

🔵 **[G-SFR-555]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSymbolPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `insertSchulSymbolPage`

🔵 **[G-SFR-556]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `insertSchulSymbol`

🔵 **[G-SFR-557]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSymbolPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `updateSchulSymbolPage`

🔵 **[G-SFR-558]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `updateSchulSymbol`

🔵 **[G-SFR-559]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `deleteSchulSymbol`

🔵 **[G-SFR-560]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSymbolFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `deleteSchulSymbolFile`

🔵 **[G-SFR-561]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolTmplatView`

🔵 **[G-SFR-562]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesList`

🔵 **[G-SFR-563]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmList`

🔵 **[G-SFR-564]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmListCount`

🔵 **[G-SFR-565]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesStat`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesStat`

🔵 **[G-SFR-566]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberChartInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberChartInfo`

🔵 **[G-SFR-567]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectVisitCount`

🔵 **[G-SFR-568]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitYearCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectVisitYearCount`

🔵 **[G-SFR-569]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmStat`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmStat`

🔵 **[G-SFR-570]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmStatCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmStatCount`

🔵 **[G-SFR-571]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesExcelDown`

🔵 **[G-SFR-572]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuView`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest)를 통해 menuView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `menuView`

🔵 **[G-SFR-573]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectVisitSmList`

🔵 **[G-SFR-574]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectVoteSmListCount`

🔵 **[G-SFR-575]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuYearSortCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectMenuYearSortCount`

🔵 **[G-SFR-576]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuDetailCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectMenuDetailCount`

🔵 **[G-SFR-577]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesList`

🔵 **[G-SFR-578]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesSmList`

🔵 **[G-SFR-579]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesSmListCount`

🔵 **[G-SFR-580]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMngrAccesInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `insertMngrAccesInfo`

🔵 **[G-SFR-581]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesCount`

🔵 **[G-SFR-582]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesListAjax`

🔵 **[G-SFR-583]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mngrAccesExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `mngrAccesExcelDown`

🔵 **[G-SFR-584]** Core _(confidence: 60%)_

THE SYSTEM SHALL `visitView`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: Model)를 통해 visitView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitView`

🔵 **[G-SFR-585]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitSmList`

🔵 **[G-SFR-586]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitSmListCount`

🔵 **[G-SFR-587]** Core _(confidence: 60%)_

THE SYSTEM SHALL `visitAjaxView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitAjaxView`

🔵 **[G-SFR-588]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitCount`

🔵 **[G-SFR-589]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitYearCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitYearCount`

🔵 **[G-SFR-590]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitTodayToal`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitTodayToal`

🔵 **[G-SFR-591]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `selectTmplatList`

🔵 **[G-SFR-592]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createTmplatPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `createTmplatPage`

🔵 **[G-SFR-593]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excuteTmplatInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `excuteTmplatInfo`

🔵 **[G-SFR-594]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `selectTmplatListAjax`

🔵 **[G-SFR-595]** Core _(confidence: 60%)_

THE SYSTEM SHALL `previewTmplat`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 previewTmplat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `previewTmplat`

🔵 **[G-SFR-596]** Core _(confidence: 60%)_

THE SYSTEM SHALL `previewSubTmplat`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 previewSubTmplat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `previewSubTmplat`

🔵 **[G-SFR-597]** Core _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFilesCntsChg`메서드  (입력: fromFileName: File, copyFileName: File, tempID: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `copyDirectoryFilesCntsChg`

🔵 **[G-SFR-598]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteTmplatImgFile`메서드  (입력: commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `deleteTmplatImgFile`

🔵 **[G-SFR-599]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteList`

🔵 **[G-SFR-600]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteSmList`

🔵 **[G-SFR-601]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteSmListCount`

🔵 **[G-SFR-602]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteListPagingCount2`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteListPagingCount2`

🔵 **[G-SFR-603]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVotePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `insertVotePage`

🔵 **[G-SFR-604]** Core _(confidence: 60%)_

THE SYSTEM SHALL `viewVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 viewVote 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `viewVote`

🔵 **[G-SFR-605]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateVotePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `updateVotePage`

🔵 **[G-SFR-606]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `updateVote`

🔵 **[G-SFR-607]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `insertVote`

🔵 **[G-SFR-608]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `deleteVote`

🔵 **[G-SFR-609]** Core _(confidence: 60%)_

THE SYSTEM SHALL `copyVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `copyVote`

🔵 **[G-SFR-610]** Core _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `xlsxToList`

🔵 **[G-SFR-611]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidg`

🔵 **[G-SFR-612]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `insertWidg`

🔵 **[G-SFR-613]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `updateWidg`

🔵 **[G-SFR-614]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHtml`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgHtml`

🔵 **[G-SFR-615]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteWidgData`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `deleteWidgData`

🔵 **[G-SFR-616]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteImage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `deleteImage`

🔵 **[G-SFR-617]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgDataList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgDataList`

🔵 **[G-SFR-618]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSimpleSvList`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectSimpleSvList`

🔵 **[G-SFR-619]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHistList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `selectWidgHistList`

🔵 **[G-SFR-620]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `insertWidgHist`

🔵 **[G-SFR-621]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `deleteAllWidg`

🔵 **[G-SFR-622]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `updateWidgHist`

🔵 **[G-SFR-623]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgImgFileList`메서드  (입력: model: ModelMap, commonMap: CommonMap, request: HttpServletRequest)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `selectWidgImgFileList`

🔵 **[G-SFR-624]** Core _(confidence: 60%)_

THE SYSTEM SHALL `widgIconTypePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, commonMap: CommonMap, type)를 통해 widgIconTypePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `widgIconTypePage`

🔵 **[G-SFR-625]** Core _(confidence: 60%)_

THE SYSTEM SHALL `typeWidgIconInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, type)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `typeWidgIconInfo`

🔵 **[G-SFR-626]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `selectSysList`

🔵 **[G-SFR-627]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsFileList`메서드  (입력: model: ModelMap, commonMap: CommonMap, request: HttpServletRequest)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `selectCntntsFileList`

🔵 **[G-SFR-628]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCntntsFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `insertCntntsFile`

🔵 **[G-SFR-629]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteCntntsFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `deleteCntntsFile`

🔵 **[G-SFR-630]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChBbsList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChBbsList`

🔵 **[G-SFR-631]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChBbsInfo`

🔵 **[G-SFR-632]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertChBbsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChBbsPage`

🔵 **[G-SFR-633]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertChBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChBbsInfo`

🔵 **[G-SFR-634]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChBbsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChBbsPage`

🔵 **[G-SFR-635]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateBbsInfo`

🔵 **[G-SFR-636]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `deleteBbsInfo`

🔵 **[G-SFR-637]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChIrInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChIrInfo`

🔵 **[G-SFR-638]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChIrView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChIrView`

🔵 **[G-SFR-639]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChIrInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChIrInfo`

🔵 **[G-SFR-640]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChSchdulInfo`

🔵 **[G-SFR-641]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChSchdulView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChSchdulView`

🔵 **[G-SFR-642]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChSchdulInfo`

🔵 **[G-SFR-643]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChSchdulInfo`

🔵 **[G-SFR-644]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `deleteChSchdulInfo`

🔵 **[G-SFR-645]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChVoteInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChVoteInfo`

🔵 **[G-SFR-646]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChVote`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChVote`

🔵 **[G-SFR-647]** Core _(confidence: 60%)_

THE SYSTEM SHALL `voteCompt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `voteCompt`

🔵 **[G-SFR-648]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChVoteView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChVoteView`

🔵 **[G-SFR-649]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChInfo`

🔵 **[G-SFR-650]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChBaseInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChBaseInfo`

🔵 **[G-SFR-651]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChOperPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChOperPage`

🔵 **[G-SFR-652]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChOperAt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChOperAt`

🔵 **[G-SFR-653]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChScrinInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChScrinInfo`

🔵 **[G-SFR-654]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChTmplatInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChTmplatInfo`

🔵 **[G-SFR-655]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChImgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChImgInfo`

🔵 **[G-SFR-656]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteChImgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `deleteChImgInfo`

🔵 **[G-SFR-657]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChBbsLoInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChBbsLoInfo`

🔵 **[G-SFR-658]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChMberList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChMberList`

🔵 **[G-SFR-659]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChMberInfo`

🔵 **[G-SFR-660]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `insertChMberInfo`

🔵 **[G-SFR-661]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `insertClasMberInfo`

🔵 **[G-SFR-662]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChmConfmAtInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `updateChmConfmAtInfo`

🔵 **[G-SFR-663]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `deleteChMberInfo`

🔵 **[G-SFR-664]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSrchMberList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectSrchMberList`

🔵 **[G-SFR-665]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChAdminInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChAdminInfo`

🔵 **[G-SFR-666]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChViewList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectChViewList`

🔵 **[G-SFR-667]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `insertClasHmpgPage`

🔵 **[G-SFR-668]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCvHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvHmpgInfo`

🔵 **[G-SFR-669]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCvHmpgManage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvHmpgManage`

🔵 **[G-SFR-670]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCvClasAjaxList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvClasAjaxList`

🔵 **[G-SFR-671]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCvTmplatView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvTmplatView`

🔵 **[G-SFR-672]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertCvClasHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `insertCvClasHmpgInfo`

🔵 **[G-SFR-673]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietCalendarView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDietCalendarView`

🔵 **[G-SFR-674]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDvList`

🔵 **[G-SFR-675]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietDetailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDietDetailView`

🔵 **[G-SFR-676]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectIndvdlView`

🔵 **[G-SFR-677]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectCpyrhtView`

🔵 **[G-SFR-678]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtSubView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectCpyrhtSubView`

🔵 **[G-SFR-679]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectEmailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectEmailView`

🔵 **[G-SFR-680]** Core _(confidence: 60%)_

THE SYSTEM SHALL `loginPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 loginPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `loginPage`

🔵 **[G-SFR-681]** Core _(confidence: 60%)_

THE SYSTEM SHALL `login`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `login`

🔵 **[G-SFR-682]** Core _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `logout`

🔵 **[G-SFR-683]** Core _(confidence: 70%)_

THE SYSTEM SHALL `searchIdPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchIdPage`

🔵 **[G-SFR-684]** Core _(confidence: 70%)_

THE SYSTEM SHALL `searchId`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchId`

🔵 **[G-SFR-685]** Core _(confidence: 70%)_

THE SYSTEM SHALL `searchPwPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchPwPage`

🔵 **[G-SFR-686]** Core _(confidence: 70%)_

THE SYSTEM SHALL `searchPwResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchPwResult`

🔵 **[G-SFR-687]** Core _(confidence: 60%)_

THE SYSTEM SHALL `certiPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiPage`

🔵 **[G-SFR-688]** Core _(confidence: 60%)_

THE SYSTEM SHALL `certiResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiResult 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiResult`

🔵 **[G-SFR-689]** Core _(confidence: 60%)_

THE SYSTEM SHALL `certiSucc`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiSucc 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiSucc`

🔵 **[G-SFR-690]** Core _(confidence: 60%)_

THE SYSTEM SHALL `demoLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `demoLogin`

🔵 **[G-SFR-691]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMberAcces`메서드  (입력: mberInfo: Map<String, Object>, connectTy: String, sysId: String, request: HttpServletRequest)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `insertMberAcces`

🔵 **[G-SFR-692]** Core _(confidence: 60%)_

THE SYSTEM SHALL `iframeTest`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 iframeTest 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `iframeTest`

🔵 **[G-SFR-693]** Core _(confidence: 60%)_

THE SYSTEM SHALL `nfuAction`메서드  (입력: request: HttpServletRequest, model: ModelMap)를 통해 nfuAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `nfuAction`

🔵 **[G-SFR-694]** Core _(confidence: 60%)_

THE SYSTEM SHALL `indexAction`메서드  (입력: request: HttpServletRequest, model: ModelMap)를 통해 indexAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `indexAction`

🔵 **[G-SFR-695]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mainAction`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, sysId, model: ModelMap)를 통해 mainAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `mainAction`

🔵 **[G-SFR-696]** Core _(confidence: 60%)_

THE SYSTEM SHALL `subAction`메서드  (입력: request: HttpServletRequest, map: CommonMap, sysId, model: ModelMap)를 통해 subAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `subAction`

🔵 **[G-SFR-697]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: bbsId: String, bbsTy: String, rowCo: String)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `selectNttList`

🔵 **[G-SFR-698]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectDietList`메서드  (입력: sysId: String)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `selectDietList`

🔵 **[G-SFR-699]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttList`

🔵 **[G-SFR-700]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttPage`

🔵 **[G-SFR-701]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttInfo`

🔵 **[G-SFR-702]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttCnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttCnInfo`

🔵 **[G-SFR-703]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectConfmAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectConfmAt`

🔵 **[G-SFR-704]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttInfo`

🔵 **[G-SFR-705]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttPage`

🔵 **[G-SFR-706]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttInfo`

🔵 **[G-SFR-707]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttConfmAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttConfmAt`

🔵 **[G-SFR-708]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttInfo`

🔵 **[G-SFR-709]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttFile`

🔵 **[G-SFR-710]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPhtoView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectPhtoView`

🔵 **[G-SFR-711]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap, redirectAttributes: RedirectAttributes)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttAnswer`

🔵 **[G-SFR-712]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttAnswer`

🔵 **[G-SFR-713]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttAnswer`

🔵 **[G-SFR-714]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsId`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateBbsId`

🔵 **[G-SFR-715]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNttFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttFileList`

🔵 **[G-SFR-716]** Core _(confidence: 60%)_

THE SYSTEM SHALL `confmBbsChk`메서드  (입력: userInfo: Map<String, Object>, sysID: String, confmUseAt: String, bbsAuth: Map<String, Object>, paramMap: Map<String, Object>)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `confmBbsChk`

🔵 **[G-SFR-717]** Core _(confidence: 60%)_

THE SYSTEM SHALL `iPinPageChk`메서드  (입력: bbsInfo: Map<String, Object>, model: ModelMap)를 통해 iPinPageChk 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `iPinPageChk`

🔵 **[G-SFR-718]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `fileDownChk`

🔵 **[G-SFR-719]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateNttSttus`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttSttus`

🔵 **[G-SFR-720]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectRssFeed`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, paramMap: CommonMap, sysID, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectRssFeed`

🔵 **[G-SFR-721]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsList`

🔵 **[G-SFR-722]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsPage`

🔵 **[G-SFR-723]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQrspnsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `insertQrspnsInfo`

🔵 **[G-SFR-724]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsResult`

🔵 **[G-SFR-725]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo01`메서드  (입력: sysID, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo01`

🔵 **[G-SFR-726]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo02`메서드  (입력: sysID, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo02`

🔵 **[G-SFR-727]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo03`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo03`

🔵 **[G-SFR-728]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMberIdInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectMberIdInfo`

🔵 **[G-SFR-729]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMbClasHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectMbClasHmpgInfo`

🔵 **[G-SFR-730]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo04`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo04`

🔵 **[G-SFR-731]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo`

🔵 **[G-SFR-732]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSbscrbInfo`

🔵 **[G-SFR-733]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `updateSbscrbInfo`

🔵 **[G-SFR-734]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `updateChldrnInfo`

🔵 **[G-SFR-735]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberSysInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `deleteMberSysInfo`

🔵 **[G-SFR-736]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `deleteChldrnInfo`

🔵 **[G-SFR-737]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertChldrnInfo`

🔵 **[G-SFR-738]** Core _(confidence: 60%)_

THE SYSTEM SHALL `secsnMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `secsnMberInfo`

🔵 **[G-SFR-739]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSbscrbInstt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSbscrbInstt`

🔵 **[G-SFR-740]** Core _(confidence: 60%)_

THE SYSTEM SHALL `indvdlinfoAgerPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 indvdlinfoAgerPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `indvdlinfoAgerPage`

🔵 **[G-SFR-741]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAgreAt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertAgreAt`

🔵 **[G-SFR-742]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMberTyPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertMberTyPage`

🔵 **[G-SFR-743]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertMberTy`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertMberTy`

🔵 **[G-SFR-744]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectClsfList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectClsfList`

🔵 **[G-SFR-745]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSysClasList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSysClasList`

🔵 **[G-SFR-746]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbPinPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbPinPage`

🔵 **[G-SFR-747]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbPin`메서드  (입력: sysID, model: ModelMap, response: HttpServletResponse, paramMap: CommonMap, request: HttpServletRequest)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbPin`

🔵 **[G-SFR-748]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSubImgInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `selectSubImgInfo`

🔵 **[G-SFR-749]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSubImgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSubImgPage`

🔵 **[G-SFR-750]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSubImgInfo`

🔵 **[G-SFR-751]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSubImgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateSubImgPage`

🔵 **[G-SFR-752]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateSubImgInfo`

🔵 **[G-SFR-753]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSubImgInfo`

🔵 **[G-SFR-754]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSubImgFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSubImgFile`

🔵 **[G-SFR-755]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectLogoInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `selectLogoInfo`

🔵 **[G-SFR-756]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSchulSongPage`

🔵 **[G-SFR-757]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertLogoInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertLogoInfo`

🔵 **[G-SFR-758]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateLogoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateLogoPage`

🔵 **[G-SFR-759]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateLogoInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateLogoInfo`

🔵 **[G-SFR-760]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSchulSong`

🔵 **[G-SFR-761]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteLogoFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteLogoFile`

🔵 **[G-SFR-762]** Core _(confidence: 60%)_

THE SYSTEM SHALL `applyHmpg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, paramMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `applyHmpg`

🔵 **[G-SFR-763]** Core _(confidence: 60%)_

THE SYSTEM SHALL `sitemapAction`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, sysId, model: ModelMap)를 통해 sitemapAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `sitemapAction`

🔵 **[G-SFR-764]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createMenuUrl`메서드  (입력: menuInfo: Map, menuList: List)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `createMenuUrl`

🔵 **[G-SFR-765]** Core _(confidence: 70%)_

THE SYSTEM SHALL `findCnncMenuInfo`메서드  (입력: menuList: List, menuId: Object)를 통해 항목을 검색해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `findCnncMenuInfo`

🔵 **[G-SFR-766]** Core _(confidence: 60%)_

THE SYSTEM SHALL `schdulCalendarView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulCalendarView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `schdulCalendarView`

🔵 **[G-SFR-767]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectSvList`

🔵 **[G-SFR-768]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectWidgSvList`

🔵 **[G-SFR-769]** Core _(confidence: 60%)_

THE SYSTEM SHALL `schdulDetailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulDetailView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `schdulDetailView`

🔵 **[G-SFR-770]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectSimpleSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectSimpleSvList`

🔵 **[G-SFR-771]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteViewList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `selectVoteViewList`

🔵 **[G-SFR-772]** Core _(confidence: 60%)_

THE SYSTEM SHALL `viewVote`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 viewVote 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `viewVote`

🔵 **[G-SFR-773]** Core _(confidence: 60%)_

THE SYSTEM SHALL `voteCompt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `voteCompt`

🔵 **[G-SFR-774]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteListPagingCount2`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `selectVoteListPagingCount2`

🔵 **[G-SFR-775]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHistList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `selectWidgHistList`

🔵 **[G-SFR-776]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgBakView`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `selectWidgBakView`

🔵 **[G-SFR-777]** Core _(confidence: 60%)_

THE SYSTEM SHALL `changeBakWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `changeBakWidgHist`

🔵 **[G-SFR-778]** Core _(confidence: 60%)_

THE SYSTEM SHALL `preHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/AuthenticInterceptor.java` - method `preHandle`

🔵 **[G-SFR-779]** Core _(confidence: 60%)_

THE SYSTEM SHALL `postHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object, modelAndView: ModelAndView)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - method `postHandle`

🔵 **[G-SFR-780]** Core _(confidence: 60%)_

THE SYSTEM SHALL `preHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - method `preHandle`

🔵 **[G-SFR-781]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`함수  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `selectFileList`

🔵 **[G-SFR-782]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`함수  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileDelete`

🔵 **[G-SFR-783]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`함수  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `excelFileDown`

🔵 **[G-SFR-784]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `selectFileList`

🔵 **[G-SFR-785]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileDelete`

🔵 **[G-SFR-786]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`메서드  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `excelFileDown`

🔵 **[G-SFR-787]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `selectFileList`

🔵 **[G-SFR-788]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileDelete`

🔵 **[G-SFR-789]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`메서드  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `excelFileDown`

🔵 **[G-SFR-790]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`함수  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectMap`

🔵 **[G-SFR-791]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`함수  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectObject`

🔵 **[G-SFR-792]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectList`함수  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectList`

🔵 **[G-SFR-793]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`함수  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectPageList`

🔵 **[G-SFR-794]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`메서드  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectMap`

🔵 **[G-SFR-795]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`메서드  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectObject`

🔵 **[G-SFR-796]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectList`

🔵 **[G-SFR-797]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`메서드  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectPageList`

🔵 **[G-SFR-798]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`메서드  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectMap`

🔵 **[G-SFR-799]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`메서드  (입력: sqlId: String, paramMap: Map)를 통해 데이터를 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectObject`

🔵 **[G-SFR-800]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectList`

🔵 **[G-SFR-801]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`메서드  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 데이터를 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectPageList`

🔵 **[G-SFR-802]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileDelete`

🔵 **[G-SFR-803]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasMber`메서드  (입력: userInfo: Map, insttCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMber`

🔵 **[G-SFR-804]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasMber`메서드  (입력: userInfo: Map, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMber`

🔵 **[G-SFR-805]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createAppleHeader`메서드  (입력: sysId: String, menuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createAppleHeader`

🔵 **[G-SFR-806]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeader`메서드  (입력: sysId: String, menuList: List, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeader`

🔵 **[G-SFR-807]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebLeft`메서드  (입력: sysId: String, menuList: List, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLeft`

🔵 **[G-SFR-808]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeaderTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeaderTmplat`

🔵 **[G-SFR-809]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeaderTmplat_3rdLev`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeaderTmplat_3rdLev`

🔵 **[G-SFR-810]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createMobileHeaderTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createMobileHeaderTmplat`

🔵 **[G-SFR-811]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebLeftTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLeftTmplat`

🔵 **[G-SFR-812]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebTab`메서드  (입력: sysId: String, tabList: List, cnncMenuList: List, menuList: List, tmplatMenuId: String)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebTab`

🔵 **[G-SFR-813]** Core _(confidence: 70%)_

THE SYSTEM SHALL `findCnncMenuInfo`메서드  (입력: cnncMenuList: List, cncMenuId: Object)를 통해 항목을 검색해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `findCnncMenuInfo`

🔵 **[G-SFR-814]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createMenuUrl`메서드  (입력: menuInfo: Map, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createMenuUrl`

🔵 **[G-SFR-815]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createSubImg`메서드  (입력: sysId: String, subImgPath: String, subImgNm: String)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createSubImg`

🔵 **[G-SFR-816]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createWebLogo`메서드  (입력: sysId: String, sysNm: String, logoPath: String, logoNm: String)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLogo`

🔵 **[G-SFR-817]** Core _(confidence: 60%)_

THE SYSTEM SHALL `isWeekend`메서드  (입력: date: long)를 통해 isWeekend 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `isWeekend`

🔵 **[G-SFR-818]** Core _(confidence: 60%)_

THE SYSTEM SHALL `put`메서드  (입력: key: String, value: Object)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `put`

🔵 **[G-SFR-819]** Core _(confidence: 60%)_

THE SYSTEM SHALL `containsKey`메서드  (입력: key: String)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `containsKey`

🔵 **[G-SFR-820]** Core _(confidence: 60%)_

THE SYSTEM SHALL `containsValue`메서드  (입력: value: Object)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `containsValue`

🔵 **[G-SFR-821]** Core _(confidence: 60%)_

THE SYSTEM SHALL `entrySet`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> Set<Entry<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `entrySet`

🔵 **[G-SFR-822]** Core _(confidence: 60%)_

THE SYSTEM SHALL `keySet`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> Set<String>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `keySet`

🔵 **[G-SFR-823]** Core _(confidence: 60%)_

THE SYSTEM SHALL `putAll`메서드  (입력: m: Map<? extends String, ?extends Object>)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `putAll`

🔵 **[G-SFR-824]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuAccessCheck`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, sysId: String, menuTy: String)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `menuAccessCheck`

🔵 **[G-SFR-825]** Core _(confidence: 60%)_

THE SYSTEM SHALL `noneMenuIdAccess`메서드  (입력: paramMap: CommonMap, userInfo: Map<String, Object>, sysInfo: Map<String, Object>)를 통해 noneMenuIdAccess 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `noneMenuIdAccess`

🔵 **[G-SFR-826]** Core _(confidence: 60%)_

THE SYSTEM SHALL `clasHmpgAccessCheck`메서드  (입력: userInfo: Map<String, Object>, chMberInfo: Map<String, Object>, sysId: String)를 통해 clasHmpgAccessCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `clasHmpgAccessCheck`

🔵 **[G-SFR-827]** Core _(confidence: 70%)_

THE SYSTEM SHALL `createPageTag`메서드  (입력: request: HttpServletRequest, totalCo: int, listCo: int, paramMap: Map)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `createPageTag`

🔵 **[G-SFR-828]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resolveArgument`메서드  (입력: arg0: MethodParameter, arg1: ModelAndViewContainer, arg2: NativeWebRequest, arg3: WebDataBinderFactory)를 통해 resolveArgument 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - method `resolveArgument`

🔵 **[G-SFR-829]** Core _(confidence: 60%)_

THE SYSTEM SHALL `supportsParameter`메서드  (입력: arg0: MethodParameter)를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - method `supportsParameter`

🔵 **[G-SFR-830]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuInitAt`메서드 를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `menuInitAt`

🔵 **[G-SFR-831]** Core _(confidence: 60%)_

THE SYSTEM SHALL `menuUpdateAt`메서드 를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `menuUpdateAt`

🔵 **[G-SFR-832]** Core _(confidence: 70%)_

THE SYSTEM SHALL `initMenuInfo`메서드 를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `initMenuInfo`

🔵 **[G-SFR-833]** Core _(confidence: 70%)_

THE SYSTEM SHALL `getMenuInfo`메서드  (입력: sysId: String, menuId: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `getMenuInfo`

🔵 **[G-SFR-834]** Core _(confidence: 70%)_

THE SYSTEM SHALL `getMenuLocTitle`메서드  (입력: sysId: String, menuId: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `getMenuLocTitle`

🔵 **[G-SFR-835]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnInitAt`메서드 를 통해 조건을 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `domnInitAt`

🔵 **[G-SFR-836]** Core _(confidence: 70%)_

THE SYSTEM SHALL `initDomnInfo`메서드  (입력: domnList: List)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `initDomnInfo`

🔵 **[G-SFR-837]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resetSysDomn`메서드  (입력: domnList: List)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `resetSysDomn`

🔵 **[G-SFR-838]** Core _(confidence: 60%)_

THE SYSTEM SHALL `matchSysDomn`메서드  (입력: request: HttpServletRequest)를 통해 matchSysDomn 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `matchSysDomn`

🔵 **[G-SFR-839]** Core _(confidence: 70%)_

THE SYSTEM SHALL `setSessionInfo`메서드  (입력: request: HttpServletRequest, attrNm: String, attrValue: Object)를 통해 값을 설정해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `setSessionInfo`

🔵 **[G-SFR-840]** Core _(confidence: 70%)_

THE SYSTEM SHALL `getSessionInfo`메서드  (입력: request: HttpServletRequest, attrNm: String)를 통해 값을 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionInfo`

🔵 **[G-SFR-841]** Core _(confidence: 70%)_

THE SYSTEM SHALL `getSessionSysInfo`메서드  (입력: request: HttpServletRequest, sysId: String)를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionSysInfo`

🔵 **[G-SFR-842]** Core _(confidence: 70%)_

THE SYSTEM SHALL `getSessionUserInfo`메서드  (입력: request: HttpServletRequest, sysId: String)를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionUserInfo`

🔵 **[G-SFR-843]** Core _(confidence: 60%)_

THE SYSTEM SHALL `sampleMethod`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/poiComboSample.java` - method `sampleMethod`

## 3. 인터페이스 요구사항 (G-INR-*)

🔵 **[G-INR-001]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgApi`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, sysId)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgApi`

## 4. 데이터 요구사항 (G-DAR-*)

🔵 **[G-DAR-001]** Core _(confidence: 65%)_

THE SYSTEM SHALL AltibaseClobStringTypeHandler 타입을 정의하여 AltibaseClobStringTypeHandler 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/AltibaseClobStringTypeHandler.java` - struct `AltibaseClobStringTypeHandler`

🔵 **[G-DAR-002]** Core _(confidence: 65%)_

THE SYSTEM SHALL ComDefaultCodeVO 타입을 정의하여 ComDefaultCodeVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - struct `ComDefaultCodeVO`

🔵 **[G-DAR-003]** Core _(confidence: 65%)_

THE SYSTEM SHALL ComDefaultVO 타입을 정의하여 ComDefaultVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - struct `ComDefaultVO`

🔵 **[G-DAR-004]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComCrossSiteHndlr 타입을 정의하고, 필수 필드 [HIGHEST_SPECIAL, specialCharactersRepresentation]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - struct `EgovComCrossSiteHndlr`

🔵 **[G-DAR-005]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComExcepHndlr 타입을 정의하여 EgovComExcepHndlr 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComExcepHndlr.java` - struct `EgovComExcepHndlr`

🔵 **[G-DAR-006]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComOthersExcepHndlr 타입을 정의하여 EgovComOthersExcepHndlr 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComOthersExcepHndlr.java` - struct `EgovComOthersExcepHndlr`

🔵 **[G-DAR-007]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComponentChecker 타입을 정의하고, 필수 필드 [context]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComponentChecker.java` - struct `EgovComponentChecker`

🔵 **[G-DAR-008]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComTraceHandler 타입을 정의하여 EgovComTraceHandler 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComTraceHandler.java` - struct `EgovComTraceHandler`

🔵 **[G-DAR-009]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovMessageSource 타입을 정의하여 EgovMessageSource 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java` - struct `EgovMessageSource`

🔵 **[G-DAR-010]** Core _(confidence: 65%)_

THE SYSTEM SHALL HTMLTagFilter 타입을 정의하여 HTMLTagFilter 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java` - struct `HTMLTagFilter`

🔵 **[G-DAR-011]** Core _(confidence: 65%)_

THE SYSTEM SHALL HTMLTagFilterRequestWrapper 타입을 정의하여 HTMLTagFilterRequestWrapper 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java` - struct `HTMLTagFilterRequestWrapper`

🔵 **[G-DAR-012]** Core _(confidence: 65%)_

THE SYSTEM SHALL ImagePaginationRenderer 타입을 정의하여 ImagePaginationRenderer 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java` - struct `ImagePaginationRenderer`

🔵 **[G-DAR-013]** Core _(confidence: 65%)_

THE SYSTEM SHALL IncludedCompInfoVO 타입을 정의하여 IncludedCompInfoVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - struct `IncludedCompInfoVO`

🔵 **[G-DAR-014]** Core _(confidence: 65%)_

THE SYSTEM SHALL LoginVO 타입을 정의하여 LoginVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - struct `LoginVO`

🔵 **[G-DAR-015]** Core _(confidence: 65%)_

THE SYSTEM SHALL SessionVO 타입을 정의하여 SessionVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - struct `SessionVO`

🔵 **[G-DAR-016]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovDateUtil 타입을 정의하여 EgovDateUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - struct `EgovDateUtil`

🔵 **[G-DAR-017]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovFileScrty 타입을 정의하고, 필수 필드 [FILE_SEPARATOR, BUFFER_SIZE]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - struct `EgovFileScrty`

🔵 **[G-DAR-018]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovNumberUtil 타입을 정의하여 EgovNumberUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - struct `EgovNumberUtil`

🔵 **[G-DAR-019]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovStringUtil 타입을 정의하고, 필수 필드 [EMPTY]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - struct `EgovStringUtil`

🔵 **[G-DAR-020]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovUserDetailsHelper 타입을 정의하여 EgovUserDetailsHelper 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java` - struct `EgovUserDetailsHelper`

🔵 **[G-DAR-021]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovBindingInitializer 타입을 정의하여 EgovBindingInitializer 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovBindingInitializer.java` - struct `EgovBindingInitializer`

🔵 **[G-DAR-022]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovComUtlController 타입을 정의하여 EgovComUtlController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java` - struct `EgovComUtlController`

🔵 **[G-DAR-023]** Core _(confidence: 65%)_

THE SYSTEM SHALL EgovMultipartResolver 타입을 정의하여 EgovMultipartResolver 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovMultipartResolver.java` - struct `EgovMultipartResolver`

🔵 **[G-DAR-024]** Core _(confidence: 65%)_

THE SYSTEM SHALL MybatisUtils 타입을 정의하여 MybatisUtils 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/MybatisUtils.java` - struct `MybatisUtils`

🔵 **[G-DAR-025]** Core _(confidence: 65%)_

THE SYSTEM SHALL DeDeployController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - struct `DeDeployController`

🔵 **[G-DAR-026]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployFileDownload`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileDownload`

🔵 **[G-DAR-027]** Core _(confidence: 60%)_

THE SYSTEM SHALL `deployFileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commonMap: Map, deploySn: Object)를 통해 deployFileUpload 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileUpload`

🔵 **[G-DAR-028]** Core _(confidence: 65%)_

THE SYSTEM SHALL AcAcsController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - struct `AcAcsController`

🔵 **[G-DAR-029]** Core _(confidence: 60%)_

THE SYSTEM SHALL `acsFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map<String, Object>)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `acsFileUpload`

🔵 **[G-DAR-030]** Core _(confidence: 65%)_

THE SYSTEM SHALL AgAgreHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - struct `AgAgreHistController`

🔵 **[G-DAR-031]** Core _(confidence: 65%)_

THE SYSTEM SHALL AhAuthorHistController 타입을 정의하여 AhAuthorHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - struct `AhAuthorHistController`

🔵 **[G-DAR-032]** Core _(confidence: 65%)_

THE SYSTEM SHALL AmAppleMainController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - struct `AmAppleMainController`

🔵 **[G-DAR-033]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectUploadCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectUploadCnt`

🔵 **[G-DAR-034]** Core _(confidence: 65%)_

THE SYSTEM SHALL AuAuthorController 타입을 정의하여 AuAuthorController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - struct `AuAuthorController`

🔵 **[G-DAR-035]** Core _(confidence: 65%)_

THE SYSTEM SHALL BaBannerController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - struct `BaBannerController`

🔵 **[G-DAR-036]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadBannerFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `downloadBannerFile`

🔵 **[G-DAR-037]** Core _(confidence: 65%)_

THE SYSTEM SHALL BhBbsHistController 타입을 정의하여 BhBbsHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - struct `BhBbsHistController`

🔵 **[G-DAR-038]** Core _(confidence: 65%)_

THE SYSTEM SHALL BmBbsController 타입을 정의하여 BmBbsController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - struct `BmBbsController`

🔵 **[G-DAR-039]** Core _(confidence: 65%)_

THE SYSTEM SHALL BuBackupController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - struct `BuBackupController`

🔵 **[G-DAR-040]** Core _(confidence: 60%)_

THE SYSTEM SHALL `restorePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 restorePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `restorePage`

🔵 **[G-DAR-041]** Core _(confidence: 60%)_

THE SYSTEM SHALL `restore`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `restore`

🔵 **[G-DAR-042]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectRestoreFileChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectRestoreFileChk`

🔵 **[G-DAR-043]** Core _(confidence: 65%)_

THE SYSTEM SHALL BuSkllListController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - struct `BuSkllListController`

🔵 **[G-DAR-044]** Core _(confidence: 65%)_

THE SYSTEM SHALL CdCmmncodeController 타입을 정의하여 CdCmmncodeController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - struct `CdCmmncodeController`

🔵 **[G-DAR-045]** Core _(confidence: 65%)_

THE SYSTEM SHALL ClClasHmpgController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - struct `ClClasHmpgController`

🔵 **[G-DAR-046]** Core _(confidence: 65%)_

THE SYSTEM SHALL ClClasManageController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - struct `ClClasManageController`

🔵 **[G-DAR-047]** Core _(confidence: 65%)_

THE SYSTEM SHALL CmCntntsController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - struct `CmCntntsController`

🔵 **[G-DAR-048]** Core _(confidence: 65%)_

THE SYSTEM SHALL CsCsnstController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - struct `CsCsnstController`

🔵 **[G-DAR-049]** Core _(confidence: 65%)_

THE SYSTEM SHALL DiDietController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - struct `DiDietController`

🔵 **[G-DAR-050]** Core _(confidence: 65%)_

THE SYSTEM SHALL DmConfirmController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - struct `DmConfirmController`

🔵 **[G-DAR-051]** Core _(confidence: 60%)_

THE SYSTEM SHALL `dataStdListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - method `dataStdListExcelDownload`

🔵 **[G-DAR-052]** Core _(confidence: 65%)_

THE SYSTEM SHALL DmDomnController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - struct `DmDomnController`

🔵 **[G-DAR-053]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnListExcelDownload`

🔵 **[G-DAR-054]** Core _(confidence: 65%)_

THE SYSTEM SHALL DmSnwdController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - struct `DmSnwdController`

🔵 **[G-DAR-055]** Core _(confidence: 60%)_

THE SYSTEM SHALL `domnListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnListExcelDownload`

🔵 **[G-DAR-056]** Core _(confidence: 65%)_

THE SYSTEM SHALL DmStdCodeController 타입을 정의하여 DmStdCodeController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - struct `DmStdCodeController`

🔵 **[G-DAR-057]** Core _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeListExcelDownload`

🔵 **[G-DAR-058]** Core _(confidence: 65%)_

THE SYSTEM SHALL DmTableController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - struct `DmTableController`

🔵 **[G-DAR-059]** Core _(confidence: 60%)_

THE SYSTEM SHALL `tblListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `tblListExcelDownload`

🔵 **[G-DAR-060]** Core _(confidence: 65%)_

THE SYSTEM SHALL DtDtaController 타입을 정의하여 DtDtaController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - struct `DtDtaController`

🔵 **[G-DAR-061]** Core _(confidence: 65%)_

THE SYSTEM SHALL GrGroupController 타입을 정의하여 GrGroupController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - struct `GrGroupController`

🔵 **[G-DAR-062]** Core _(confidence: 65%)_

THE SYSTEM SHALL GtGrtController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - struct `GtGrtController`

🔵 **[G-DAR-063]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadGrtFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `downloadGrtFile`

🔵 **[G-DAR-064]** Core _(confidence: 65%)_

THE SYSTEM SHALL HcHelpCommentController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - struct `HcHelpCommentController`

🔵 **[G-DAR-065]** Core _(confidence: 65%)_

THE SYSTEM SHALL HiHmpgInfoController 타입을 정의하여 HiHmpgInfoController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - struct `HiHmpgInfoController`

🔵 **[G-DAR-066]** Core _(confidence: 65%)_

THE SYSTEM SHALL HmHistController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - struct `HmHistController`

🔵 **[G-DAR-067]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelUploadPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 excelUploadPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUploadPage`

🔵 **[G-DAR-068]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelUpload`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUpload`

🔵 **[G-DAR-069]** Core _(confidence: 60%)_

THE SYSTEM SHALL `excelUploadFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUploadFile`

🔵 **[G-DAR-070]** Core _(confidence: 60%)_

THE SYSTEM SHALL `histFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `histFileUpload`

🔵 **[G-DAR-071]** Core _(confidence: 65%)_

THE SYSTEM SHALL ImInsttController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - struct `ImInsttController`

🔵 **[G-DAR-072]** Core _(confidence: 65%)_

THE SYSTEM SHALL InCpyrhtController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - struct `InCpyrhtController`

🔵 **[G-DAR-073]** Core _(confidence: 65%)_

THE SYSTEM SHALL InIndvdlController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - struct `InIndvdlController`

🔵 **[G-DAR-074]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadIndvdlFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `downloadIndvdlFile`

🔵 **[G-DAR-075]** Core _(confidence: 65%)_

THE SYSTEM SHALL InVidoperController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - struct `InVidoperController`

🔵 **[G-DAR-076]** Core _(confidence: 65%)_

THE SYSTEM SHALL JoJobShareController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - struct `JoJobShareController`

🔵 **[G-DAR-077]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadJobShareFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `downloadJobShareFile`

🔵 **[G-DAR-078]** Core _(confidence: 60%)_

THE SYSTEM SHALL `jobFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `jobFileUpload`

🔵 **[G-DAR-079]** Core _(confidence: 65%)_

THE SYSTEM SHALL lmLocationController 타입을 정의하여 lmLocationController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - struct `lmLocationController`

🔵 **[G-DAR-080]** Core _(confidence: 65%)_

THE SYSTEM SHALL MbMberHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - struct `MbMberHistController`

🔵 **[G-DAR-081]** Core _(confidence: 65%)_

THE SYSTEM SHALL MhMenuHistController 타입을 정의하여 MhMenuHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - struct `MhMenuHistController`

🔵 **[G-DAR-082]** Core _(confidence: 65%)_

THE SYSTEM SHALL MmMberController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - struct `MmMberController`

🔵 **[G-DAR-083]** Core _(confidence: 65%)_

THE SYSTEM SHALL MnMenuController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - struct `MnMenuController`

🔵 **[G-DAR-084]** Core _(confidence: 65%)_

THE SYSTEM SHALL MpMphrController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - struct `MpMphrController`

🔵 **[G-DAR-085]** Core _(confidence: 65%)_

THE SYSTEM SHALL NhNttAnHistController 타입을 정의하여 NhNttAnHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttAnHistController.java` - struct `NhNttAnHistController`

🔵 **[G-DAR-086]** Core _(confidence: 65%)_

THE SYSTEM SHALL NhNttHistController 타입을 정의하여 NhNttHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - struct `NhNttHistController`

🔵 **[G-DAR-087]** Core _(confidence: 65%)_

THE SYSTEM SHALL NtNttsTotalController 타입을 정의하고, 필수 필드 [globalsProperties]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - struct `NtNttsTotalController`

🔵 **[G-DAR-088]** Core _(confidence: 65%)_

THE SYSTEM SHALL PhPrmotController 타입을 정의하여 PhPrmotController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - struct `PhPrmotController`

🔵 **[G-DAR-089]** Core _(confidence: 65%)_

THE SYSTEM SHALL PmPopupController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - struct `PmPopupController`

🔵 **[G-DAR-090]** Core _(confidence: 65%)_

THE SYSTEM SHALL PnPresnatnController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - struct `PnPresnatnController`

🔵 **[G-DAR-091]** Core _(confidence: 60%)_

THE SYSTEM SHALL `uploadPresnatnResultPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 uploadPresnatnResultPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `uploadPresnatnResultPage`

🔵 **[G-DAR-092]** Core _(confidence: 60%)_

THE SYSTEM SHALL `uploadPresnatnResultList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `uploadPresnatnResultList`

🔵 **[G-DAR-093]** Core _(confidence: 60%)_

THE SYSTEM SHALL `presnatnFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map<String, Object>)를 통해 컬렉션을 반환해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `presnatnFileUpload`

🔵 **[G-DAR-094]** Core _(confidence: 65%)_

THE SYSTEM SHALL QmQrController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - struct `QmQrController`

🔵 **[G-DAR-095]** Core _(confidence: 60%)_

THE SYSTEM SHALL `qrCodeDownload`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `qrCodeDownload`

🔵 **[G-DAR-096]** Core _(confidence: 65%)_

THE SYSTEM SHALL QNMasterController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - struct `QNMasterController`

🔵 **[G-DAR-097]** Core _(confidence: 70%)_

THE SYSTEM SHALL `save`메서드  (입력: sysID, mre: MultipartHttpServletRequest, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 저장해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `save`

🔵 **[G-DAR-098]** Core _(confidence: 60%)_

THE SYSTEM SHALL `resSave`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resSave`

🔵 **[G-DAR-099]** Core _(confidence: 65%)_

THE SYSTEM SHALL QsQestnrController 타입을 정의하여 QsQestnrController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - struct `QsQestnrController`

🔵 **[G-DAR-100]** Core _(confidence: 65%)_

THE SYSTEM SHALL QsQustnrController 타입을 정의하여 QsQustnrController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - struct `QsQustnrController`

🔵 **[G-DAR-101]** Core _(confidence: 65%)_

THE SYSTEM SHALL QuQuickController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - struct `QuQuickController`

🔵 **[G-DAR-102]** Core _(confidence: 65%)_

THE SYSTEM SHALL RmReqstController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - struct `RmReqstController`

🔵 **[G-DAR-103]** Core _(confidence: 60%)_

THE SYSTEM SHALL `reqstExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, paramMap: CommonMap, sysId)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `reqstExcelDownload`

🔵 **[G-DAR-104]** Core _(confidence: 65%)_

THE SYSTEM SHALL ScSchedulController 타입을 정의하여 ScSchedulController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - struct `ScSchedulController`

🔵 **[G-DAR-105]** Core _(confidence: 65%)_

THE SYSTEM SHALL SmDataManageController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - struct `SmDataManageController`

🔵 **[G-DAR-106]** Core _(confidence: 65%)_

THE SYSTEM SHALL SmSysController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - struct `SmSysController`

🔵 **[G-DAR-107]** Core _(confidence: 65%)_

THE SYSTEM SHALL SmSystemInfoController 타입을 정의하여 SmSystemInfoController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSystemInfoController.java` - struct `SmSystemInfoController`

🔵 **[G-DAR-108]** Core _(confidence: 65%)_

THE SYSTEM SHALL SsSchulSongController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - struct `SsSchulSongController`

🔵 **[G-DAR-109]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadSchulSongFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `downloadSchulSongFile`

🔵 **[G-DAR-110]** Core _(confidence: 65%)_

THE SYSTEM SHALL SsSchulSymbolController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - struct `SsSchulSymbolController`

🔵 **[G-DAR-111]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadSchulSymbolFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `downloadSchulSymbolFile`

🔵 **[G-DAR-112]** Core _(confidence: 65%)_

THE SYSTEM SHALL StMberAccesController 타입을 정의하여 StMberAccesController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - struct `StMberAccesController`

🔵 **[G-DAR-113]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesStatExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesStatExcelDownload`

🔵 **[G-DAR-114]** Core _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesStatMonthExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesStatMonthExcelDownload`

🔵 **[G-DAR-115]** Core _(confidence: 65%)_

THE SYSTEM SHALL StMenuController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - struct `StMenuController`

🔵 **[G-DAR-116]** Core _(confidence: 60%)_

THE SYSTEM SHALL `visitExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `visitExcelDownload`

🔵 **[G-DAR-117]** Core _(confidence: 65%)_

THE SYSTEM SHALL StMngrAccesController 타입을 정의하여 StMngrAccesController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - struct `StMngrAccesController`

🔵 **[G-DAR-118]** Core _(confidence: 65%)_

THE SYSTEM SHALL StVisitController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - struct `StVisitController`

🔵 **[G-DAR-119]** Core _(confidence: 60%)_

THE SYSTEM SHALL `visitYearExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitYearExcelDownload`

🔵 **[G-DAR-120]** Core _(confidence: 60%)_

THE SYSTEM SHALL `visitExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitExcelDownload`

🔵 **[G-DAR-121]** Core _(confidence: 65%)_

THE SYSTEM SHALL TmTmplatController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - struct `TmTmplatController`

🔵 **[G-DAR-122]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadTmpImg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `downloadTmpImg`

🔵 **[G-DAR-123]** Core _(confidence: 60%)_

THE SYSTEM SHALL `uploadTmplatImgFile`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, paramMap: CommonMap, tmplatId: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `uploadTmplatImgFile`

🔵 **[G-DAR-124]** Core _(confidence: 65%)_

THE SYSTEM SHALL VmVoteController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - struct `VmVoteController`

🔵 **[G-DAR-125]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteFile`

🔵 **[G-DAR-126]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteListFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteListFile`

🔵 **[G-DAR-127]** Core _(confidence: 60%)_

THE SYSTEM SHALL `voteFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `voteFileUpload`

🔵 **[G-DAR-128]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteResult`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteResult`

🔵 **[G-DAR-129]** Core _(confidence: 65%)_

THE SYSTEM SHALL WmWidgController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - struct `WmWidgController`

🔵 **[G-DAR-130]** Core _(confidence: 60%)_

THE SYSTEM SHALL `uploadImage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `uploadImage`

🔵 **[G-DAR-131]** Core _(confidence: 65%)_

THE SYSTEM SHALL WmWidgHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - struct `WmWidgHistController`

🔵 **[G-DAR-132]** Core _(confidence: 65%)_

THE SYSTEM SHALL WmWidgImgController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - struct `WmWidgImgController`

🔵 **[G-DAR-133]** Core _(confidence: 60%)_

THE SYSTEM SHALL `uploadWidgIconImgFile`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, tmplatId: String)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `uploadWidgIconImgFile`

🔵 **[G-DAR-134]** Core _(confidence: 65%)_

THE SYSTEM SHALL CntntsFileManageController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - struct `CntntsFileManageController`

🔵 **[G-DAR-135]** Core _(confidence: 65%)_

THE SYSTEM SHALL CvChCntntsController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - struct `CvChCntntsController`

🔵 **[G-DAR-136]** Core _(confidence: 65%)_

THE SYSTEM SHALL CvChMangeController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - struct `CvChMangeController`

🔵 **[G-DAR-137]** Core _(confidence: 65%)_

THE SYSTEM SHALL CvChMberController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - struct `CvChMberController`

🔵 **[G-DAR-138]** Core _(confidence: 65%)_

THE SYSTEM SHALL CvChViewController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - struct `CvChViewController`

🔵 **[G-DAR-139]** Core _(confidence: 65%)_

THE SYSTEM SHALL DvDietViewController 타입을 정의하여 DvDietViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - struct `DvDietViewController`

🔵 **[G-DAR-140]** Core _(confidence: 65%)_

THE SYSTEM SHALL IvIndvdlViewController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - struct `IvIndvdlViewController`

🔵 **[G-DAR-141]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadCpyrhtDocFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `downloadCpyrhtDocFile`

🔵 **[G-DAR-142]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadCpyrhtLawFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `downloadCpyrhtLawFile`

🔵 **[G-DAR-143]** Core _(confidence: 65%)_

THE SYSTEM SHALL loLoginController 타입을 정의하여 loLoginController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - struct `loLoginController`

🔵 **[G-DAR-144]** Core _(confidence: 65%)_

THE SYSTEM SHALL MAMainController 타입을 정의하여 MAMainController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - struct `MAMainController`

🔵 **[G-DAR-145]** Core _(confidence: 65%)_

THE SYSTEM SHALL NANttController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - struct `NANttController`

🔵 **[G-DAR-146]** Core _(confidence: 60%)_

THE SYSTEM SHALL `nttFileUpload`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 nttFileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `nttFileUpload`

🔵 **[G-DAR-147]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `fileDownload`

🔵 **[G-DAR-148]** Core _(confidence: 65%)_

THE SYSTEM SHALL QrQrspnsController 타입을 정의하여 QrQrspnsController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - struct `QrQrspnsController`

🔵 **[G-DAR-149]** Core _(confidence: 60%)_

THE SYSTEM SHALL `downloadResult`메서드  (입력: sysID, response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `downloadResult`

🔵 **[G-DAR-150]** Core _(confidence: 65%)_

THE SYSTEM SHALL sbSbscrbController 타입을 정의하여 sbSbscrbController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - struct `sbSbscrbController`

🔵 **[G-DAR-151]** Core _(confidence: 65%)_

THE SYSTEM SHALL SiSubImgLogoController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - struct `SiSubImgLogoController`

🔵 **[G-DAR-152]** Core _(confidence: 65%)_

THE SYSTEM SHALL SPSitemapController 타입을 정의하여 SPSitemapController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - struct `SPSitemapController`

🔵 **[G-DAR-153]** Core _(confidence: 65%)_

THE SYSTEM SHALL SvSchedulViewController 타입을 정의하여 SvSchedulViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - struct `SvSchedulViewController`

🔵 **[G-DAR-154]** Core _(confidence: 65%)_

THE SYSTEM SHALL VvVoteViewController 타입을 정의하여 VvVoteViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - struct `VvVoteViewController`

🔵 **[G-DAR-155]** Core _(confidence: 65%)_

THE SYSTEM SHALL WhWidgHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - struct `WhWidgHistController`

🔵 **[G-DAR-156]** Core _(confidence: 65%)_

THE SYSTEM SHALL AuthenticInterceptor 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/AuthenticInterceptor.java` - struct `AuthenticInterceptor`

🔵 **[G-DAR-157]** Core _(confidence: 65%)_

THE SYSTEM SHALL SystemBaseInterceptor 타입을 정의하여 SystemBaseInterceptor 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - struct `SystemBaseInterceptor`

🔵 **[G-DAR-158]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonDAO 타입을 정의하여 CommonDAO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - struct `CommonDAO`

🔵 **[G-DAR-159]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonFileDAO 타입을 정의하여 CommonFileDAO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java` - struct `CommonFileDAO`

🔵 **[G-DAR-160]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`함수  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileUpload`

🔵 **[G-DAR-161]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`함수  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileDownload`

🔵 **[G-DAR-162]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonFileService 타입을 정의하여 CommonFileService 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - struct `CommonFileService`

🔵 **[G-DAR-163]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileUpload`

🔵 **[G-DAR-164]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileDownload`

🔵 **[G-DAR-165]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonFileServiceImpl 타입을 정의하여 CommonFileServiceImpl 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - struct `CommonFileServiceImpl`

🔵 **[G-DAR-166]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 컬렉션을 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileUpload`

🔵 **[G-DAR-167]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileDownload`

🔵 **[G-DAR-168]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 새 리소스를 생성해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `insertQuery`

🔵 **[G-DAR-169]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `updateQuery`

🔵 **[G-DAR-170]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `deleteQuery`

🔵 **[G-DAR-171]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonService 타입을 정의하여 CommonService 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - struct `CommonService`

🔵 **[G-DAR-172]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 새 리소스를 생성해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `insertQuery`

🔵 **[G-DAR-173]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `updateQuery`

🔵 **[G-DAR-174]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `deleteQuery`

🔵 **[G-DAR-175]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonServiceImpl 타입을 정의하여 CommonServiceImpl 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - struct `CommonServiceImpl`

🔵 **[G-DAR-176]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 새 리소스를 생성해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `insertQuery`

🔵 **[G-DAR-177]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `updateQuery`

🔵 **[G-DAR-178]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `deleteQuery`

🔵 **[G-DAR-179]** Core _(confidence: 65%)_

THE SYSTEM SHALL loLoginVO 타입을 정의하여 loLoginVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - struct `loLoginVO`

🔵 **[G-DAR-180]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonFileController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - struct `CommonFileController`

🔵 **[G-DAR-181]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 fileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileUpload`

🔵 **[G-DAR-182]** Core _(confidence: 60%)_

THE SYSTEM SHALL `coFileUpload`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 coFileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `coFileUpload`

🔵 **[G-DAR-183]** Core _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commandMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileDownload`

🔵 **[G-DAR-184]** Core _(confidence: 65%)_

THE SYSTEM SHALL AddonCompressionUtil 타입을 정의하여 AddonCompressionUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - struct `AddonCompressionUtil`

🔵 **[G-DAR-185]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonAuth 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - struct `CommonAuth`

🔵 **[G-DAR-186]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonBuilderClass 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - struct `CommonBuilderClass`

🔵 **[G-DAR-187]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonGlobals 타입을 정의하고, 필수 필드 [GLOBALS_FILE]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java` - struct `CommonGlobals`

🔵 **[G-DAR-188]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonHoliday 타입을 정의하여 CommonHoliday 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - struct `CommonHoliday`

🔵 **[G-DAR-189]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonLog 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonLog.java` - struct `CommonLog`

🔵 **[G-DAR-190]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonMap 타입을 정의하여 CommonMap 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - struct `CommonMap`

🔵 **[G-DAR-191]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonMenuAccess 타입을 정의하여 CommonMenuAccess 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - struct `CommonMenuAccess`

🔵 **[G-DAR-192]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonMetaClass 타입을 정의하여 CommonMetaClass 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMetaClass.java` - struct `CommonMetaClass`

🔵 **[G-DAR-193]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonPaging 타입을 정의하여 CommonPaging 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - struct `CommonPaging`

🔵 **[G-DAR-194]** Core _(confidence: 65%)_

THE SYSTEM SHALL CommonUtil 타입을 정의하고, 필수 필드 [log, returnPath]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - struct `CommonUtil`

🔵 **[G-DAR-195]** Core _(confidence: 65%)_

THE SYSTEM SHALL CustomArgumentResolver 타입을 정의하여 CustomArgumentResolver 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - struct `CustomArgumentResolver`

🔵 **[G-DAR-196]** Core _(confidence: 65%)_

THE SYSTEM SHALL GetAccesAddrsInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/GetAccesAddrsInfo.java` - struct `GetAccesAddrsInfo`

🔵 **[G-DAR-197]** Core _(confidence: 65%)_

THE SYSTEM SHALL SystemInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - struct `SystemInfo`

🔵 **[G-DAR-198]** Core _(confidence: 65%)_

THE SYSTEM SHALL SystemSessionInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - struct `SystemSessionInfo`

🔵 **[G-DAR-199]** Core _(confidence: 65%)_

THE SYSTEM SHALL WebFilterUtil 타입을 정의하여 WebFilterUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - struct `WebFilterUtil`

🔵 **[G-DAR-200]** Core _(confidence: 65%)_

THE SYSTEM SHALL poiComboSample 타입을 정의하여 poiComboSample 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/poiComboSample.java` - struct `poiComboSample`

## 6. 보안 요구사항 (G-SER-*)

🔵 **[G-SER-001]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistList`

🔵 **[G-SER-002]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistSmList`

🔵 **[G-SER-003]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistSmListCount`

🔵 **[G-SER-004]** Core _(confidence: 60%)_

THE SYSTEM SHALL `ahAuthorHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `ahAuthorHistExcelDown`

🔵 **[G-SER-005]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorList`

🔵 **[G-SER-006]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorSmList`

🔵 **[G-SER-007]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorSmListCount`

🔵 **[G-SER-008]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorPage`

🔵 **[G-SER-009]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorMberPage`

🔵 **[G-SER-010]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorMberPage`

🔵 **[G-SER-011]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorInfo`

🔵 **[G-SER-012]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorNmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorNmInfo`

🔵 **[G-SER-013]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorInfo`

🔵 **[G-SER-014]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorUpdate`

🔵 **[G-SER-015]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `updateAuthorInfo`

🔵 **[G-SER-016]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorInfo`

🔵 **[G-SER-017]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectYAuthorMbrlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectYAuthorMbrlist`

🔵 **[G-SER-018]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNAuthorMbrlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectNAuthorMbrlist`

🔵 **[G-SER-019]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorMberList`

🔵 **[G-SER-020]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorMbrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorMbrInfo`

🔵 **[G-SER-021]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorMberInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorMberInfo`

🔵 **[G-SER-022]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectYAuthorGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectYAuthorGrplist`

🔵 **[G-SER-023]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectNAuthorGrpList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectNAuthorGrpList`

🔵 **[G-SER-024]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGrpList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorGrpList`

🔵 **[G-SER-025]** Core _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorGrpInfo`

🔵 **[G-SER-026]** Core _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorGrpInfo`

🔵 **[G-SER-027]** Core _(confidence: 60%)_

THE SYSTEM SHALL `authViewPopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 authViewPopup 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `authViewPopup`

🔵 **[G-SER-028]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectAuthorGrplist`

🔵 **[G-SER-029]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGiveList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAuthorGiveList`

🔵 **[G-SER-030]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAuthorMberList`

🔵 **[G-SER-031]** Core _(confidence: 70%)_

THE SYSTEM SHALL `initlPasswordInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `initlPasswordInfo`

🔵 **[G-SER-032]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMngrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectAuthorMngrInfo`

🔵 **[G-SER-033]** Core _(confidence: 60%)_

THE SYSTEM SHALL `selectChAuthorInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChAuthorInfo`

🔵 **[G-SER-034]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updateChAuthorInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `updateChAuthorInfo`

🔵 **[G-SER-035]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordAlert`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordAlert`

🔵 **[G-SER-036]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordPage`

🔵 **[G-SER-037]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordAfter`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordAfter`

🔵 **[G-SER-038]** Core _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordInfo`

🔵 **[G-SER-039]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuth`메서드  (입력: userInfo: Map, authorSeq: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuth`

🔵 **[G-SER-040]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuth`메서드  (입력: userInfo: Map, sysId: String, authorCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuth`

🔵 **[G-SER-041]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthCode`메서드  (입력: userInfo: Map, authorCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthCode`

🔵 **[G-SER-042]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForBbs`메서드  (입력: userInfo: Map, splitAuth: String, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForBbs`

🔵 **[G-SER-043]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForChBbs`메서드  (입력: userInfo: Map, splitAuth: String, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForChBbs`

🔵 **[G-SER-044]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForCrud`메서드  (입력: userInfo: Map, sysId: String, manageList: List)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForCrud`

🔵 **[G-SER-045]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeSuperAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeSuperAuth`

🔵 **[G-SER-046]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeAdminAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeAdminAuth`

🔵 **[G-SER-047]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasManageBbsAuth`메서드  (입력: userInfo: Map, bbsAuth: Map, sysInfo: Map, bbsPrpos: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasManageBbsAuth`

🔵 **[G-SER-048]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasBbsAuth`메서드  (입력: userInfo: Map, bbsAuth: Map, sysInfo: Map, type: String, bbsPrpos: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasBbsAuth`

🔵 **[G-SER-049]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasReqstAdminAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasReqstAdminAuth`

🔵 **[G-SER-050]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasMenuAccessAuth`메서드  (입력: userInfo: Map<String, Object>, menuAuthGroupList: List<Map<String, Object>>)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMenuAccessAuth`

🔵 **[G-SER-051]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasMenuAccessAuth`메서드  (입력: userInfo: Map<String, Object>, menuAuthGroup: Map<String, Object>)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMenuAccessAuth`

🔵 **[G-SER-052]** Core _(confidence: 60%)_

THE SYSTEM SHALL `chkMenuAuth`메서드  (입력: menuInfo: Map)를 통해 chkMenuAuth 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `chkMenuAuth`

🔵 **[G-SER-053]** Core _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeCMSAccessAuth`메서드  (입력: request: HttpServletRequest, userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeCMSAccessAuth`

---

## 요약

| Metric | Value |
|--------|-------|
| Total Requirements | 1097 |
| Functional Requirements | 843 |
| Interface Requirements | 1 |
| Data Requirements | 200 |
| Security Requirements | 53 |
| 🟢 MVP | 0 |
| 🔵 Core | 1097 |
| 🟡 Product | 0 |
| Overall Confidence | 62.9% |
