---
spec_name: klic-nforu-legacy
status: draft
confidence: 63.8%
generated_at: 2026-01-26 20:38:05
source: auto-reverse
---

# klic-nforu-legacy Requirements (Auto-Generated)

> ⚠️ **Draft Status**: 이 스펙은 자동 생성되었습니다. 리뷰 후 승인하세요.

## Representative Requirement

🟢 **[G-SFR-LEGACY-001]** MVP
WHEN 사용자가 레거시 nForU 기능을 요청하면
THE SYSTEM SHALL 기존 전자정부 프레임워크 기반 권한, 게시판, 콘텐츠, 파일 처리 동작을 보존해야 한다 (**MUST**)

### Acceptance Scenario

GIVEN 레거시 nForU 사용자가 기존 메뉴 또는 게시판 기능에 접근하고,
WHEN 요청 권한과 입력값이 유효하면,
THEN THE SYSTEM SHALL 기존 서비스와 호환되는 응답을 반환해야 한다 (**MUST**)

## Analyzed Files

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
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovBindingInitializer.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovMultipartResolver.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/MybatisUtils.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttAnHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSystemInfoController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/AuthenticInterceptor.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonLog.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMetaClass.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/GetAccesAddrsInfo.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/poiComboSample.java`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/font/XEIcon-2.3.3/gulpfile.babel.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/font/XEIcon-2.3.3/src/template/assets/js/jquery.mktShare.1.0.0.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/font/XEIcon-2.3.3/src/template/assets/js/xeicon.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/con_com.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/con_com2.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/html5shiv.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/jquery.bxslider.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/jquery.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/jquery.rwdImageMaps.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/examples/colorbox/jquery.colorbox-min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/jquery.mCustomScrollbar.concat.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/jquery.mCustomScrollbar.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery-1.11.0.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery-1.9.1.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery-2.1.0.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery-ui-1.10.4.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery.mCustomScrollbar.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery.mousewheel-3.0.6.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/minified/jquery.mousewheel.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/uncompressed/jquery.mCustomScrollbar.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/uncompressed/jquery.mousewheel-3.0.6.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/mCustomScrollbar/js/uncompressed/jquery.mousewheel.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/ScrollMagic.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/slick-1.8.1/slick/slick.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/slick-1.8.1/slick/slick.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/slick.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/00_common/js/up_pop.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/cheditor.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/AC_OETags.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/color_picker.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/dialog.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/flash.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/google_map.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/icon.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/image.html5.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/image.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/image_upload_flash.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/image_url.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/link.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/media.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/swfobject.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/symbol.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/table.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/editor/cheditor/popup/js/table_modify.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/font/XEIcon-2.3.3/gulpfile.babel.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/font/XEIcon-2.3.3/src/template/assets/js/jquery.mktShare.1.0.0.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/font/XEIcon-2.3.3/src/template/assets/js/xeicon.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/A01_main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/A02_main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/A_common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/common-scroll.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/con_com.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/html5shiv.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/jquery-ui.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/jquery.cookie.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/jquery.min.1.11.0.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/modernizr-2.6.2.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/00_common/layout/slick.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ad/de/deploy.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/admin.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/am/custom.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/am/jquery.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/hc/bootstrap.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/hc/bootstrap.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/hc/npm.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/mn/jquery-sortable-lists.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/mn/jquery-sortable-lists.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/qn/survey.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/sc/fullcalendar/fullcalendar.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/sc/fullcalendar/gcal.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/sc/fullcalendar/lib/moment.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/sc/fullcalendar/locale-all.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/st/Nwagon.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/ap/wm/widget.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/calendar.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/Chart.bundle.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/Chart.bundle.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/Chart.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/Chart.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/com/clasHmpg.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/00081/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/00081/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/00082/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/00082/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/jquery.bxslider.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/jquery.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/cv/template/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/js_developer.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/co/na/faq/faq.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/common-scroll.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/dataTables.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/dataTables.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/fileUpload.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/html5shiv.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery-confirm.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery-ui.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.bpopup.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.easing.1.3.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.form.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.form.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.pajinate.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/jquery.showLoading.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/select2.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/T3001/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/T3001/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/T3001/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/T3001_sub/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00041/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00041/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00041/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00042/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00042/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/00042/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/html5shiv.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/jquery-3.1.1.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/jquery.bxslider.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/jquery.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/slick-1.8.1/slick/slick.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/slick-1.8.1/slick/slick.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01001/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01002/A_common.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01002/modernizr-2.6.2.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/template/01002/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/util/ajax-cross-origin/js/jquery.ajax-cross-origin.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/jquery-3.1.1.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/jquery-ui-1.12.1/external/jquery/jquery.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/jquery-ui-1.12.1/jquery-ui.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/jquery-ui-1.12.1/jquery-ui.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/jquery.bxslider.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/layout.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/main.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/slick-1.8.1/slick/slick.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/slick-1.8.1/slick/slick.min.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/apple/sub.js`
- `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/webapp/js/web/common/common.js`

## Functional Requirements

### Medium Confidence (60-79%)

**REQ-001** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AltibaseClobStringTypeHandler 타입을 정의하여 AltibaseClobStringTypeHandler 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/AltibaseClobStringTypeHandler.java` - struct `AltibaseClobStringTypeHandler`

**REQ-002** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `AltibaseClobStringTypeHandler`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> {
		super();
	}

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/AltibaseClobStringTypeHandler.java` - method `AltibaseClobStringTypeHandler`

**REQ-003** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `valueOf`메서드  (입력: s: String)를 통해 valueOf 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/AltibaseClobStringTypeHandler.java` - method `valueOf`

**REQ-004** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ComDefaultCodeVO 타입을 정의하여 ComDefaultCodeVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - struct `ComDefaultCodeVO`

**REQ-005** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCodeId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getCodeId`

**REQ-006** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setCodeId`메서드  (입력: codeId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setCodeId`

**REQ-007** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCode`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getCode`

**REQ-008** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setCode`메서드  (입력: code: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setCode`

**REQ-009** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCodeNm`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getCodeNm`

**REQ-010** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setCodeNm`메서드  (입력: codeNm: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setCodeNm`

**REQ-011** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCodeDc`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getCodeDc`

**REQ-012** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setCodeDc`메서드  (입력: codeDc: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setCodeDc`

**REQ-013** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTableNm`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getTableNm`

**REQ-014** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setTableNm`메서드  (입력: tableNm: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setTableNm`

**REQ-015** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getHaveDetailCondition`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getHaveDetailCondition`

**REQ-016** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setHaveDetailCondition`메서드  (입력: haveDetailCondition: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setHaveDetailCondition`

**REQ-017** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDetailCondition`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `getDetailCondition`

**REQ-018** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setDetailCondition`메서드  (입력: detailCondition: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `setDetailCondition`

**REQ-019** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `toString`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultCodeVO.java` - method `toString`

**REQ-020** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ComDefaultVO 타입을 정의하여 ComDefaultVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - struct `ComDefaultVO`

**REQ-021** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getFirstIndex`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getFirstIndex`

**REQ-022** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setFirstIndex`메서드  (입력: firstIndex: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setFirstIndex`

**REQ-023** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getLastIndex`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getLastIndex`

**REQ-024** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setLastIndex`메서드  (입력: lastIndex: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setLastIndex`

**REQ-025** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRecordCountPerPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getRecordCountPerPage`

**REQ-026** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setRecordCountPerPage`메서드  (입력: recordCountPerPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setRecordCountPerPage`

**REQ-027** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSearchCondition`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getSearchCondition`

**REQ-028** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSearchCondition`메서드  (입력: searchCondition: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setSearchCondition`

**REQ-029** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSearchKeyword`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getSearchKeyword`

**REQ-030** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSearchKeyword`메서드  (입력: searchKeyword: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setSearchKeyword`

**REQ-031** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSearchUseYn`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getSearchUseYn`

**REQ-032** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSearchUseYn`메서드  (입력: searchUseYn: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setSearchUseYn`

**REQ-033** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPageIndex`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getPageIndex`

**REQ-034** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPageIndex`메서드  (입력: pageIndex: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setPageIndex`

**REQ-035** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPageUnit`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getPageUnit`

**REQ-036** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPageUnit`메서드  (입력: pageUnit: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setPageUnit`

**REQ-037** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPageSize`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getPageSize`

**REQ-038** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPageSize`메서드  (입력: pageSize: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setPageSize`

**REQ-039** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `toString`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `toString`

**REQ-040** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSearchKeywordFrom`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getSearchKeywordFrom`

**REQ-041** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSearchKeywordFrom`메서드  (입력: searchKeywordFrom: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setSearchKeywordFrom`

**REQ-042** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSearchKeywordTo`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `getSearchKeywordTo`

**REQ-043** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSearchKeywordTo`메서드  (입력: searchKeywordTo: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ComDefaultVO.java` - method `setSearchKeywordTo`

**REQ-044** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComCrossSiteHndlr 타입을 정의하고, 필수 필드 [HIGHEST_SPECIAL, specialCharactersRepresentation]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - struct `EgovComCrossSiteHndlr`

**REQ-045** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `EgovComCrossSiteHndlr`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> {
		super();
		init();
	}

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `EgovComCrossSiteHndlr`

**REQ-046** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `release`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `release`

**REQ-047** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `doStartTag`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `doStartTag`

**REQ-048** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `doEndTag`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `doEndTag`

**REQ-049** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `out`메서드  (입력: pageContext: PageContext, escapeXml: boolean, obj: Object)를 통해 out 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `out`

**REQ-050** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `out2`메서드  (입력: pageContext: PageContext, escapeXml: boolean, obj: Object)를 통해 out2 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `out2`

**REQ-051** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setValue`메서드  (입력: value: Object)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `setValue`

**REQ-052** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setDefault`메서드  (입력: def: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `setDefault`

**REQ-053** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setEscapeXml`메서드  (입력: escapeXml: boolean)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComCrossSiteHndlr.java` - method `setEscapeXml`

**REQ-054** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComExcepHndlr 타입을 정의하여 EgovComExcepHndlr 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComExcepHndlr.java` - struct `EgovComExcepHndlr`

**REQ-055** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `occur`메서드  (입력: ex: Exception, packageName: String)를 통해 occur 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComExcepHndlr.java` - method `occur`

**REQ-056** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComOthersExcepHndlr 타입을 정의하여 EgovComOthersExcepHndlr 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComOthersExcepHndlr.java` - struct `EgovComOthersExcepHndlr`

**REQ-057** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `occur`메서드  (입력: exception: Exception, packageName: String)를 통해 occur 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComOthersExcepHndlr.java` - method `occur`

**REQ-058** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComponentChecker 타입을 정의하고, 필수 필드 [context]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComponentChecker.java` - struct `EgovComponentChecker`

**REQ-059** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setApplicationContext`메서드  (입력: context: ApplicationContext)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComponentChecker.java` - method `setApplicationContext`

**REQ-060** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasComponent`메서드  (입력: componentName: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComponentChecker.java` - method `hasComponent`

**REQ-061** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComTraceHandler 타입을 정의하여 EgovComTraceHandler 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComTraceHandler.java` - struct `EgovComTraceHandler`

**REQ-062** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `todo`메서드  (입력: clazz: Class<?>, message: String)를 통해 todo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovComTraceHandler.java` - method `todo`

**REQ-063** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovMessageSource 타입을 정의하여 EgovMessageSource 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java` - struct `EgovMessageSource`

**REQ-064** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setReloadableResourceBundleMessageSource`메서드  (입력: reloadableResourceBundleMessageSource: ReloadableResourceBundleMessageSource)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java` - method `setReloadableResourceBundleMessageSource`

**REQ-065** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getReloadableResourceBundleMessageSource`메서드 를 통해 값을 조회해야 한다 -> ReloadableResourceBundleMessageSource

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java` - method `getReloadableResourceBundleMessageSource`

**REQ-066** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMessage`메서드  (입력: code: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/EgovMessageSource.java` - method `getMessage`

**REQ-067** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HTMLTagFilter 타입을 정의하여 HTMLTagFilter 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java` - struct `HTMLTagFilter`

**REQ-068** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `doFilter`메서드  (입력: request: ServletRequest, response: ServletResponse, chain: FilterChain)를 통해 doFilter 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java` - method `doFilter`

**REQ-069** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `init`메서드  (입력: config: FilterConfig)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java` - method `init`

**REQ-070** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `destroy`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilter.java` - method `destroy`

**REQ-071** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HTMLTagFilterRequestWrapper 타입을 정의하여 HTMLTagFilterRequestWrapper 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java` - struct `HTMLTagFilterRequestWrapper`

**REQ-072** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `HTMLTagFilterRequestWrapper`메서드  (입력: request: HttpServletRequest)를 통해 HTMLTagFilterRequestWrapper 작업을 수행해야 한다 -> {
		super(request);
	}

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java` - method `HTMLTagFilterRequestWrapper`

**REQ-073** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getParameterValues`메서드  (입력: parameter: String)를 통해 값을 조회해야 한다 -> String[]

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java` - method `getParameterValues`

**REQ-074** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getParameter`메서드  (입력: parameter: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/filter/HTMLTagFilterRequestWrapper.java` - method `getParameter`

**REQ-075** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ImagePaginationRenderer 타입을 정의하여 ImagePaginationRenderer 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java` - struct `ImagePaginationRenderer`

**REQ-076** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `ImagePaginationRenderer`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> {

	}

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java` - method `ImagePaginationRenderer`

**REQ-077** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initVariables`메서드 를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java` - method `initVariables`

**REQ-078** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setServletContext`메서드  (입력: servletContext: ServletContext)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/ImagePaginationRenderer.java` - method `setServletContext`

**REQ-079** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL IncludedCompInfoVO 타입을 정의하여 IncludedCompInfoVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - struct `IncludedCompInfoVO`

**REQ-080** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getName`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `getName`

**REQ-081** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setName`메서드  (입력: name: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `setName`

**REQ-082** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getListUrl`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `getListUrl`

**REQ-083** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setListUrl`메서드  (입력: listUrl: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `setListUrl`

**REQ-084** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOrder`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `getOrder`

**REQ-085** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setOrder`메서드  (입력: order: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `setOrder`

**REQ-086** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getGid`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `getGid`

**REQ-087** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setGid`메서드  (입력: gid: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/IncludedCompInfoVO.java` - method `setGid`

**REQ-088** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL LoginVO 타입을 정의하여 LoginVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - struct `LoginVO`

**REQ-089** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getId`

**REQ-090** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setId`메서드  (입력: id: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setId`

**REQ-091** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getName`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getName`

**REQ-092** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setName`메서드  (입력: name: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setName`

**REQ-093** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getIhidNum`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getIhidNum`

**REQ-094** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setIhidNum`메서드  (입력: ihidNum: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setIhidNum`

**REQ-095** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getEmail`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getEmail`

**REQ-096** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setEmail`메서드  (입력: email: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setEmail`

**REQ-097** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPassword`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getPassword`

**REQ-098** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPassword`메서드  (입력: password: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setPassword`

**REQ-099** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPasswordHint`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getPasswordHint`

**REQ-100** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPasswordHint`메서드  (입력: passwordHint: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setPasswordHint`

**REQ-101** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPasswordCnsr`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getPasswordCnsr`

**REQ-102** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPasswordCnsr`메서드  (입력: passwordCnsr: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setPasswordCnsr`

**REQ-103** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getUserSe`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getUserSe`

**REQ-104** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setUserSe`메서드  (입력: userSe: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setUserSe`

**REQ-105** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOrgnztId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getOrgnztId`

**REQ-106** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setOrgnztId`메서드  (입력: orgnztId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setOrgnztId`

**REQ-107** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getUniqId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getUniqId`

**REQ-108** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setUniqId`메서드  (입력: uniqId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setUniqId`

**REQ-109** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getUrl`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getUrl`

**REQ-110** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setUrl`메서드  (입력: url: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setUrl`

**REQ-111** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getIp`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getIp`

**REQ-112** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setIp`메서드  (입력: ip: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setIp`

**REQ-113** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDn`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getDn`

**REQ-114** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setDn`메서드  (입력: dn: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setDn`

**REQ-115** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOrgnztNm`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `getOrgnztNm`

**REQ-116** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setOrgnztNm`메서드  (입력: orgnztNm: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/LoginVO.java` - method `setOrgnztNm`

**REQ-117** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SessionVO 타입을 정의하여 SessionVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - struct `SessionVO`

**REQ-118** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSUserId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getSUserId`

**REQ-119** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSUserId`메서드  (입력: userId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setSUserId`

**REQ-120** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSUserNm`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getSUserNm`

**REQ-121** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSUserNm`메서드  (입력: userNm: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setSUserNm`

**REQ-122** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSEmail`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getSEmail`

**REQ-123** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSEmail`메서드  (입력: email: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setSEmail`

**REQ-124** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSUserSe`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getSUserSe`

**REQ-125** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSUserSe`메서드  (입력: userSe: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setSUserSe`

**REQ-126** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOrgnztId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getOrgnztId`

**REQ-127** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setOrgnztId`메서드  (입력: orgnztId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setOrgnztId`

**REQ-128** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getUniqId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `getUniqId`

**REQ-129** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setUniqId`메서드  (입력: uniqId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/SessionVO.java` - method `setUniqId`

**REQ-130** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovDateUtil 타입을 정의하여 EgovDateUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - struct `EgovDateUtil`

**REQ-131** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addYearMonthDay`메서드  (입력: sDate: String, year: int, month: int, day: int)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addYearMonthDay`

**REQ-132** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addYear`메서드  (입력: dateStr: String, year: int)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addYear`

**REQ-133** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addMonth`메서드  (입력: dateStr: String, month: int)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addMonth`

**REQ-134** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addDay`메서드  (입력: dateStr: String, day: int)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addDay`

**REQ-135** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDaysDiff`메서드  (입력: sDate1: String, sDate2: String)를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `getDaysDiff`

**REQ-136** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkDate`메서드  (입력: sDate: String)를 통해 checkDate 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `checkDate`

**REQ-137** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkDate`메서드  (입력: year: String, month: String, day: String)를 통해 checkDate 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `checkDate`

**REQ-138** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `convertDate`메서드  (입력: strSource: String, fromDateFormat: String, toDateFormat: String, strTimeZone: String)를 통해 형식을 변환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `convertDate`

**REQ-139** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `formatDate`메서드  (입력: sDate: String, ch: String)를 통해 formatDate 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `formatDate`

**REQ-140** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `formatTime`메서드  (입력: sTime: String, ch: String)를 통해 formatTime 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `formatTime`

**REQ-141** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `leapYear`메서드  (입력: year: int)를 통해 leapYear 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `leapYear`

**REQ-142** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isLeapYear`메서드  (입력: year: int)를 통해 isLeapYear 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `isLeapYear`

**REQ-143** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getToday`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `getToday`

**REQ-144** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCurrentDate`메서드  (입력: dateType: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `getCurrentDate`

**REQ-145** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `convertDate`메서드  (입력: sDate: String, sTime: String, sFormatStr: String)를 통해 형식을 변환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `convertDate`

**REQ-146** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRandomDate`메서드  (입력: sDate1: String, sDate2: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `getRandomDate`

**REQ-147** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `toLunar`메서드  (입력: sDate: String)를 통해 toLunar 작업을 수행해야 한다 -> Map<String, String>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `toLunar`

**REQ-148** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `toSolar`메서드  (입력: sDate: String, iLeapMonth: int)를 통해 toSolar 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `toSolar`

**REQ-149** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `convertWeek`메서드  (입력: sWeek: String)를 통해 형식을 변환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `convertWeek`

**REQ-150** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `validDate`메서드  (입력: sDate: String)를 통해 validDate 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `validDate`

**REQ-151** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `validDate`메서드  (입력: sDate: String, sWeek: int)를 통해 validDate 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `validDate`

**REQ-152** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `validTime`메서드  (입력: sTime: String)를 통해 validTime 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `validTime`

**REQ-153** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addYMDtoWeek`메서드  (입력: sDate: String, year: int, month: int, day: int)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addYMDtoWeek`

**REQ-154** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addYMDtoDayTime`메서드  (입력: sDate: String, sTime: String, year: int, month: int, day: int, hour: int, minute: int, formatStr: String)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `addYMDtoDayTime`

**REQ-155** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `datetoInt`메서드  (입력: sDate: String)를 통해 datetoInt 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `datetoInt`

**REQ-156** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `timetoInt`메서드  (입력: sTime: String)를 통해 timetoInt 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `timetoInt`

**REQ-157** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `validChkDate`메서드  (입력: dateStr: String)를 통해 validChkDate 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `validChkDate`

**REQ-158** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `validChkTime`메서드  (입력: timeStr: String)를 통해 validChkTime 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovDateUtil.java` - method `validChkTime`

**REQ-159** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovFileScrty 타입을 정의하고, 필수 필드 [FILE_SEPARATOR, BUFFER_SIZE]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - struct `EgovFileScrty`

**REQ-160** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptFile`메서드  (입력: source: String, target: String)를 통해 encryptFile 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encryptFile`

**REQ-161** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decryptFile`메서드  (입력: source: String, target: String)를 통해 decryptFile 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `decryptFile`

**REQ-162** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encodeBinary`메서드  (입력: data: byte[])를 통해 encodeBinary 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encodeBinary`

**REQ-163** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encode`메서드  (입력: data: String)를 통해 encode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encode`

**REQ-164** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decodeBinary`메서드  (입력: data: String)를 통해 decodeBinary 작업을 수행해야 한다 -> byte[]

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `decodeBinary`

**REQ-165** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decode`메서드  (입력: data: String)를 통해 decode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `decode`

**REQ-166** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptPassword`메서드  (입력: data: String)를 통해 encryptPassword 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encryptPassword`

**REQ-167** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptPassword`메서드  (입력: password: String, id: String)를 통해 encryptPassword 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encryptPassword`

**REQ-168** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptPassword`메서드  (입력: data: String, salt: byte[])를 통해 encryptPassword 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `encryptPassword`

**REQ-169** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkPassword`메서드  (입력: data: String, encoded: String, salt: byte[])를 통해 checkPassword 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovFileScrty.java` - method `checkPassword`

**REQ-170** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovNumberUtil 타입을 정의하여 EgovNumberUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - struct `EgovNumberUtil`

**REQ-171** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRandomNum`메서드  (입력: startNum: int, endNum: int)를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getRandomNum`

**REQ-172** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNumSearchCheck`메서드  (입력: sourceInt: int, searchInt: int)를 통해 값을 조회해야 한다 -> Boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getNumSearchCheck`

**REQ-173** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNumToStrCnvr`메서드  (입력: srcNumber: int)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getNumToStrCnvr`

**REQ-174** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNumToDateCnvr`메서드  (입력: srcNumber: int)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getNumToDateCnvr`

**REQ-175** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNumberValidCheck`메서드  (입력: checkStr: String)를 통해 값을 조회해야 한다 -> Boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getNumberValidCheck`

**REQ-176** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNumberCnvr`메서드  (입력: srcNumber: int, cnvrSrcNumber: int, cnvrTrgtNumber: int)를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `getNumberCnvr`

**REQ-177** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkRlnoInteger`메서드  (입력: srcNumber: double)를 통해 checkRlnoInteger 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovNumberUtil.java` - method `checkRlnoInteger`

**REQ-178** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovStringUtil 타입을 정의하고, 필수 필드 [EMPTY]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - struct `EgovStringUtil`

**REQ-179** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cutString`메서드  (입력: source: String, output: String, slength: int)를 통해 cutString 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `cutString`

**REQ-180** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cutString`메서드  (입력: source: String, slength: int)를 통해 cutString 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `cutString`

**REQ-181** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isEmpty`메서드  (입력: str: String)를 통해 isEmpty 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `isEmpty`

**REQ-182** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `remove`메서드  (입력: str: String, remove: char)를 통해 항목을 제거해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `remove`

**REQ-183** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `removeCommaChar`메서드  (입력: str: String)를 통해 항목을 제거해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `removeCommaChar`

**REQ-184** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `removeMinusChar`메서드  (입력: str: String)를 통해 항목을 제거해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `removeMinusChar`

**REQ-185** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `replace`메서드  (입력: source: String, subject: String, object: String)를 통해 replace 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `replace`

**REQ-186** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `replaceOnce`메서드  (입력: source: String, subject: String, object: String)를 통해 replaceOnce 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `replaceOnce`

**REQ-187** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `replaceChar`메서드  (입력: source: String, subject: String, object: String)를 통해 replaceChar 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `replaceChar`

**REQ-188** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `indexOf`메서드  (입력: str: String, searchStr: String)를 통해 indexOf 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `indexOf`

**REQ-189** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decode`메서드  (입력: sourceStr: String, compareStr: String, returnStr: String, defaultStr: String)를 통해 decode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `decode`

**REQ-190** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decode`메서드  (입력: sourceStr: String, compareStr: String, returnStr: String)를 통해 decode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `decode`

**REQ-191** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isNullToString`메서드  (입력: object: Object)를 통해 isNullToString 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `isNullToString`

**REQ-192** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nullConvert`메서드  (입력: src: Object)를 통해 nullConvert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `nullConvert`

**REQ-193** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nullConvert`메서드  (입력: src: String)를 통해 nullConvert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `nullConvert`

**REQ-194** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zeroConvert`메서드  (입력: src: Object)를 통해 zeroConvert 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `zeroConvert`

**REQ-195** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zeroConvert`메서드  (입력: src: String)를 통해 zeroConvert 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `zeroConvert`

**REQ-196** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `removeWhitespace`메서드  (입력: str: String)를 통해 항목을 제거해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `removeWhitespace`

**REQ-197** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkHtmlView`메서드  (입력: strString: String)를 통해 checkHtmlView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `checkHtmlView`

**REQ-198** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `split`메서드  (입력: source: String, separator: String)를 통해 split 작업을 수행해야 한다 -> String[]

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `split`

**REQ-199** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `lowerCase`메서드  (입력: str: String)를 통해 lowerCase 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `lowerCase`

**REQ-200** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `upperCase`메서드  (입력: str: String)를 통해 upperCase 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `upperCase`

**REQ-201** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stripStart`메서드  (입력: str: String, stripChars: String)를 통해 stripStart 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `stripStart`

**REQ-202** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stripEnd`메서드  (입력: str: String, stripChars: String)를 통해 stripEnd 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `stripEnd`

**REQ-203** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `strip`메서드  (입력: str: String, stripChars: String)를 통해 strip 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `strip`

**REQ-204** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `split`메서드  (입력: source: String, separator: String, arraylength: int)를 통해 split 작업을 수행해야 한다 -> String[]

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `split`

**REQ-205** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRandomStr`메서드  (입력: startChr: char, endChr: char)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `getRandomStr`

**REQ-206** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getEncdDcd`메서드  (입력: srcString: String, srcCharsetNm: String, cnvrCharsetNm: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `getEncdDcd`

**REQ-207** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSpclStrCnvr`메서드  (입력: srcString: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `getSpclStrCnvr`

**REQ-208** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTimeStamp`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `getTimeStamp`

**REQ-209** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getHtmlStrCnvr`메서드  (입력: srcString: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `getHtmlStrCnvr`

**REQ-210** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addMinusChar`메서드  (입력: date: String)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovStringUtil.java` - method `addMinusChar`

**REQ-211** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovUserDetailsHelper 타입을 정의하여 EgovUserDetailsHelper 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java` - struct `EgovUserDetailsHelper`

**REQ-212** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getAuthenticatedUser`메서드 를 통해 값을 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java` - method `getAuthenticatedUser`

**REQ-213** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getAuthorities`메서드 를 통해 값을 조회해야 한다 -> List<String>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java` - method `getAuthorities`

**REQ-214** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isAuthenticated`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> Boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/util/EgovUserDetailsHelper.java` - method `isAuthenticated`

**REQ-215** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovBindingInitializer 타입을 정의하여 EgovBindingInitializer 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovBindingInitializer.java` - struct `EgovBindingInitializer`

**REQ-216** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initBinder`메서드  (입력: binder: WebDataBinder, request: WebRequest)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovBindingInitializer.java` - method `initBinder`

**REQ-217** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initBinder`메서드  (입력: binder: WebDataBinder)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovBindingInitializer.java` - method `initBinder`

**REQ-218** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovComUtlController 타입을 정의하여 EgovComUtlController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java` - struct `EgovComUtlController`

**REQ-219** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `moveToPage`메서드  (입력: linkPage, session: HttpSession, menuNo)를 통해 moveToPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java` - method `moveToPage`

**REQ-220** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `moveToPage_action`메서드  (입력: linkPage)를 통해 moveToPage_action 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java` - method `moveToPage_action`

**REQ-221** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `validate`메서드 를 통해 유효성을 검증해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovComUtlController.java` - method `validate`

**REQ-222** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL EgovMultipartResolver 타입을 정의하여 EgovMultipartResolver 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovMultipartResolver.java` - struct `EgovMultipartResolver`

**REQ-223** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `EgovMultipartResolver`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> {
    }

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovMultipartResolver.java` - method `EgovMultipartResolver`

**REQ-224** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `EgovMultipartResolver`메서드  (입력: servletContext: ServletContext)를 통해 EgovMultipartResolver 작업을 수행해야 한다 -> {
	super(servletContext);
    }

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/com/cmm/web/EgovMultipartResolver.java` - method `EgovMultipartResolver`

**REQ-225** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MybatisUtils 타입을 정의하여 MybatisUtils 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/MybatisUtils.java` - struct `MybatisUtils`

**REQ-226** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isEmpty`메서드  (입력: obj: Object)를 통해 isEmpty 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/MybatisUtils.java` - method `isEmpty`

**REQ-227** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isNotEmpty`메서드  (입력: s: String)를 통해 isNotEmpty 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/MybatisUtils.java` - method `isNotEmpty`

**REQ-228** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DeDeployController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - struct `DeDeployController`

**REQ-229** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deploy`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deploy 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deploy`

**REQ-230** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployLogin 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployLogin`

**REQ-231** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployMain`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployMain 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployMain`

**REQ-232** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployinsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployinsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployinsertPage`

**REQ-233** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployUpdatePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployUpdatePage`

**REQ-234** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployInsert 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployInsert`

**REQ-235** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployDelete`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployDelete 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployDelete`

**REQ-236** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDeployFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDeployFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `insertDeployFile`

**REQ-237** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDeployVer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `updateDeployVer`

**REQ-238** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteDeployFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deleteDeployFile`

**REQ-239** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 deployFileList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileList`

**REQ-240** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployFileDownload`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 deployFileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileDownload`

**REQ-241** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setDeployDisposition`메서드  (입력: filename: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `setDeployDisposition`

**REQ-242** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `deployFileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commonMap: Map, deploySn: Object)를 통해 deployFileUpload 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ad/de/DeDeployController.java` - method `deployFileUpload`

**REQ-243** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AcAcsController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - struct `AcAcsController`

**REQ-244** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAcsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAcsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `selectAcsList`

**REQ-245** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `modifyAcsPage`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 modifyAcsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `modifyAcsPage`

**REQ-246** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `modifyAcsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 modifyAcsInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `modifyAcsInfo`

**REQ-247** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAllAcsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAllAcsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `insertAllAcsPage`

**REQ-248** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAcsAllForm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAcsAllForm 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `insertAcsAllForm`

**REQ-249** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 xlsxToList 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `xlsxToList`

**REQ-250** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dwldAcsForm`메서드  (입력: paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 dwldAcsForm 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `dwldAcsForm`

**REQ-251** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `acsFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map<String, Object>)를 통해 acsFileUpload 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ac/web/AcAcsController.java` - method `acsFileUpload`

**REQ-252** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AgAgreHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - struct `AgAgreHistController`

**REQ-253** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMphLiselectAgreHistListst`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMphLiselectAgreHistListst 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectMphLiselectAgreHistListst`

**REQ-254** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAgreHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectAgreHistSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectAgreHistSmList`

**REQ-255** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAgreHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAgreHistSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `selectAgreHistSmListCount`

**REQ-256** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `agreHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 agreHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `agreHistExcelDown`

**REQ-257** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ag/web/AgAgreHistController.java` - method `mberTypeCheck`

**REQ-258** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AhAuthorHistController 타입을 정의하여 AhAuthorHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - struct `AhAuthorHistController`

**REQ-259** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorHistList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistList`

**REQ-260** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAhHeaderInfo`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAhHeaderInfo`

**REQ-261** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectAuthorHistSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistSmList`

**REQ-262** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorHistSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `selectAuthorHistSmListCount`

**REQ-263** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `ahAuthorHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 ahAuthorHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ah/web/AhAuthorHistController.java` - method `ahAuthorHistExcelDown`

**REQ-264** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AmAppleMainController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - struct `AmAppleMainController`

**REQ-265** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `appleMainAction`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 appleMainAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleMainAction`

**REQ-266** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `appleLoginPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 appleLoginPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleLoginPage`

**REQ-267** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `appleSysLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 appleSysLogin 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleSysLogin`

**REQ-268** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `appleLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 appleLogin 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `appleLogin`

**REQ-269** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `logout`

**REQ-270** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectTmplatView`

**REQ-271** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `changeSysIdAccssYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 changeSysIdAccssYn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `changeSysIdAccssYn`

**REQ-272** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHmCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectHmCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectHmCnt`

**REQ-273** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMberCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMberCnt`

**REQ-274** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectVisitCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectVisitCnt`

**REQ-275** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTotalVisitCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectTotalVisitCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectTotalVisitCnt`

**REQ-276** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectConfmCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectConfmCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectConfmCnt`

**REQ-277** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectVisitList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectVisitList`

**REQ-278** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMenuList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMenuList`

**REQ-279** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMonthList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMonthList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectMonthList`

**REQ-280** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectUploadCnt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectUploadCnt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectUploadCnt`

**REQ-281** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectNttList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectNttList`

**REQ-282** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectNoticeInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `selectNoticeInfo`

**REQ-283** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertNttPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertNttPage`

**REQ-284** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertNotice`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertNotice 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertNotice`

**REQ-285** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `deleteNoticeInfo`

**REQ-286** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNoticePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `updateNoticePage`

**REQ-287** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNoticeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `updateNoticeInfo`

**REQ-288** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMberAcces`메서드  (입력: mberInfo: Map<String,Object>, connectTy: String, sysId: String, request: HttpServletRequest)를 통해 insertMberAcces 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/am/web/AmAppleMainController.java` - method `insertMberAcces`

**REQ-289** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AuAuthorController 타입을 정의하여 AuAuthorController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - struct `AuAuthorController`

**REQ-290** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorList`

**REQ-291** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectAuthorSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorSmList`

**REQ-292** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorSmListCount`

**REQ-293** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAuthorPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorPage`

**REQ-294** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAuthorMberPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorMberPage`

**REQ-295** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorMberPage`

**REQ-296** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorInfo`

**REQ-297** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorNmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectAuthorNmInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorNmInfo`

**REQ-298** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAuthorInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorInfo`

**REQ-299** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorUpdate 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorUpdate`

**REQ-300** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `updateAuthorInfo`

**REQ-301** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorInfo`

**REQ-302** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectYAuthorMbrlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectYAuthorMbrlist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectYAuthorMbrlist`

**REQ-303** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNAuthorMbrlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectNAuthorMbrlist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectNAuthorMbrlist`

**REQ-304** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorMberList`

**REQ-305** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorMbrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAuthorMbrInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorMbrInfo`

**REQ-306** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorMberInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorMberInfo`

**REQ-307** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectYAuthorGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectYAuthorGrplist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectYAuthorGrplist`

**REQ-308** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNAuthorGrpList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectNAuthorGrpList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectNAuthorGrpList`

**REQ-309** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGrpList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorGrpList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `selectAuthorGrpList`

**REQ-310** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAuthorGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAuthorGrpInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `insertAuthorGrpInfo`

**REQ-311** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAuthorGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `deleteAuthorGrpInfo`

**REQ-312** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `authViewPopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 authViewPopup 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/au/web/AuAuthorController.java` - method `authViewPopup`

**REQ-313** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL BaBannerController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - struct `BaBannerController`

**REQ-314** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectbannerSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectbannerSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectbannerSysList`

**REQ-315** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBannerList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerList`

**REQ-316** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectBannerTab 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerTab`

**REQ-317** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 insertBannerPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertBannerPage`

**REQ-318** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertBannerInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertBannerInfo`

**REQ-319** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBannerInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerInfo`

**REQ-320** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerPage`

**REQ-321** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerInfo`

**REQ-322** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerOrdrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerOrdrPage`

**REQ-323** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBannerOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `updateBannerOrdr`

**REQ-324** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `deleteBannerInfo`

**REQ-325** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerCnrsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBannerCnrsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerCnrsList`

**REQ-326** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsBannerPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCnrsBannerPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertCnrsBannerPage`

**REQ-327** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsBannerInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCnrsBannerInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `insertCnrsBannerInfo`

**REQ-328** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBanInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBanInsttList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBanInsttList`

**REQ-329** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadBannerFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadBannerFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `downloadBannerFile`

**REQ-330** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `bannerFileCopyFunction`메서드  (입력: paraFromFile: String, paraCopyFile: String)를 통해 bannerFileCopyFunction 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `bannerFileCopyFunction`

**REQ-331** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `bannerAdminChk`메서드  (입력: userInfo: Map<String, Object>, sysId: String, manageList: List<Map<String, Object>>, allAt: String)를 통해 bannerAdminChk 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `bannerAdminChk`

**REQ-332** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBannerColl`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, sysId, model: ModelMap)를 통해 selectBannerColl 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ba/web/BaBannerController.java` - method `selectBannerColl`

**REQ-333** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL BhBbsHistController 타입을 정의하여 BhBbsHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - struct `BhBbsHistController`

**REQ-334** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBbsHistSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `selectBbsHistSmList`

**REQ-335** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectBbsHist 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `selectBbsHist`

**REQ-336** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `bbsHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 bbsHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bh/web/BhBbsHistController.java` - method `bbsHistExcelDown`

**REQ-337** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL BmBbsController 타입을 정의하여 BmBbsController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - struct `BmBbsController`

**REQ-338** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectBbsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsList`

**REQ-339** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectBbsView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsView`

**REQ-340** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectBbsInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsInfo`

**REQ-341** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertBbsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertBbsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `insertBbsPage`

**REQ-342** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertBbsInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `insertBbsInfo`

**REQ-343** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `updateBbsPage`

**REQ-344** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `updateBbsInfo`

**REQ-345** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteBbsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `deleteBbsInfo`

**REQ-346** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsAditManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectBbsAditManage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsAditManage`

**REQ-347** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `actionBbsAditInfo`메서드  (입력: action, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 actionBbsAditInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `actionBbsAditInfo`

**REQ-348** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBbsAditList`메서드  (입력: model: ModelMap, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectBbsAditList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bm/web/BmBbsController.java` - method `selectBbsAditList`

**REQ-349** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL BuBackupController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - struct `BuBackupController`

**REQ-350** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectBackupList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupList`

**REQ-351** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectBackupSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupSmList`

**REQ-352** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectBackupInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectBackupInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectBackupInfo`

**REQ-353** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTotalBackupInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 selectTotalBackupInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectTotalBackupInfo`

**REQ-354** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `totalBackup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 totalBackup 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `totalBackup`

**REQ-355** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `backup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 backup 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `backup`

**REQ-356** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `restorePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 restorePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `restorePage`

**REQ-357** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `totalRestore`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 totalRestore 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `totalRestore`

**REQ-358** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `restore`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 restore 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `restore`

**REQ-359** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectRestoreFileChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectRestoreFileChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `selectRestoreFileChk`

**REQ-360** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getHashcode`메서드  (입력: backupPath: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `getHashcode`

**REQ-361** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `backupDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 backupDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuBackupController.java` - method `backupDown`

**REQ-362** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL BuSkllListController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - struct `BuSkllListController`

**REQ-363** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 selectSkllList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllList`

**REQ-364** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSkllPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllPage`

**REQ-365** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllNmChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSkllNmChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllNmChk`

**REQ-366** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSkll 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkll`

**REQ-367** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllPage`

**REQ-368** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkll`

**REQ-369** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSkll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `deleteSkll`

**REQ-370** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap, response: HttpServletResponse)를 통해 selectSkllTbList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbList`

**REQ-371** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSkllTbChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbChk`

**REQ-372** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllTbPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSkllTbPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllTbPage`

**REQ-373** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllTbPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllTbPage`

**REQ-374** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSkllTb 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `insertSkllTb`

**REQ-375** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `updateSkllTb`

**REQ-376** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSkllTb`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `deleteSkllTb`

**REQ-377** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSkllTbInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSkllTbInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/bu/web/BuSkllListController.java` - method `selectSkllTbInfo`

**REQ-378** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CdCmmncodeController 타입을 정의하여 CdCmmncodeController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - struct `CdCmmncodeController`

**REQ-379** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmncodeList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeList`

**REQ-380** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmncodeInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeInfo`

**REQ-381** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmncodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCmmncodePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmncodePage`

**REQ-382** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmncodeExistYn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeExistYn`

**REQ-383** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmncodeNmExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmncodeNmExistYn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmncodeNmExistYn`

**REQ-384** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCmmncodeInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmncodeInfo`

**REQ-385** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmncodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmncodePage`

**REQ-386** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmncodeInfo`

**REQ-387** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteCmmncodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `deleteCmmncodeInfo`

**REQ-388** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmnDetailcodeList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeList`

**REQ-389** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmnDetailcodeInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeInfo`

**REQ-390** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmnDetailcodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCmmnDetailcodePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmnDetailcodePage`

**REQ-391** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmnDetailcodeExistYn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeExistYn`

**REQ-392** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCmmnDetailcodeNmExistYn`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectCmmnDetailcodeNmExistYn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `selectCmmnDetailcodeNmExistYn`

**REQ-393** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCmmnDetailcodeInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `insertCmmnDetailcodeInfo`

**REQ-394** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmnDetailcodePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmnDetailcodePage`

**REQ-395** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `updateCmmnDetailcodeInfo`

**REQ-396** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteCmmnDetailcodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cd/web/CdCmmncodeController.java` - method `deleteCmmnDetailcodeInfo`

**REQ-397** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ClClasHmpgController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - struct `ClClasHmpgController`

**REQ-398** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasHmpgSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgSysList`

**REQ-399** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasHmpgList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgList`

**REQ-400** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAllClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAllClasHmpgPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertAllClasHmpgPage`

**REQ-401** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasHmpgInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgInfo`

**REQ-402** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgPage`

**REQ-403** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasHmpgNmChk`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasHmpgNmChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasHmpgNmChk`

**REQ-404** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertClasHmpgPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertClasHmpgPage`

**REQ-405** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertClasHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertClasHmpgInfo`

**REQ-406** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAllClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAllClasHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `insertAllClasHmpgInfo`

**REQ-407** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downClasHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `downClasHmpgInfo`

**REQ-408** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createClasHmpgWorkBook`메서드  (입력: commonMap: CommonMap)를 통해 새 리소스를 생성해야 한다 -> HSSFWorkbook

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `createClasHmpgWorkBook`

**REQ-409** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createClasHmpgNttWorkBook`메서드  (입력: commonMap: CommonMap, filePath: String)를 통해 새 리소스를 생성해야 한다 -> HSSFWorkbook

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `createClasHmpgNttWorkBook`

**REQ-410** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `clasFileCopy`메서드  (입력: inFileName: String, outFileName: String)를 통해 clasFileCopy 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `clasFileCopy`

**REQ-411** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `clasHmpgNullChk`메서드  (입력: paraValue: Object)를 통해 clasHmpgNullChk 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `clasHmpgNullChk`

**REQ-412** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgYear`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgYear`

**REQ-413** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgBaseInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgBaseInfo`

**REQ-414** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateClasHmpgOperAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updateClasHmpgOperAt`

**REQ-415** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteClasHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `deleteClasHmpgInfo`

**REQ-416** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasAjaxList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasAjaxList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClasAjaxList`

**REQ-417** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectTmplatView`

**REQ-418** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `selectClMberList`

**REQ-419** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `updtClasMngrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 updtClasMngrInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasHmpgController.java` - method `updtClasMngrInfo`

**REQ-420** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ClClasManageController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - struct `ClClasManageController`

**REQ-421** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasSysList`

**REQ-422** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasList`

**REQ-423** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClasNmChk`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClasNmChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectClasNmChk`

**REQ-424** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertClasInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `insertClasInfo`

**REQ-425** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTcherList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectTcherList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `selectTcherList`

**REQ-426** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `updateClasInfo`

**REQ-427** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteClasInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `deleteClasInfo`

**REQ-428** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, mberInfo: Map<String,Object>)를 통해 insertClasHmpg 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cl/web/ClClasManageController.java` - method `insertClasHmpg`

**REQ-429** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CmCntntsController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - struct `CmCntntsController`

**REQ-430** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, type)를 통해 selectCntntsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsList`

**REQ-431** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectCntntsSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsSmList`

**REQ-432** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCntntsSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsSmListCount`

**REQ-433** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectHistSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectHistSmList`

**REQ-434** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectHistSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectHistSmListCount`

**REQ-435** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cntntsView`메서드  (입력: model: Model, paramMap: CommonMap, sysId, request: HttpServletRequest, response: HttpServletResponse)를 통해 cntntsView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsView`

**REQ-436** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectCntntsInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `selectCntntsInfo`

**REQ-437** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCntntsPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 insertCntntsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `insertCntntsPage`

**REQ-438** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `modifyCntntsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 modifyCntntsInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `modifyCntntsInfo`

**REQ-439** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cntntsHistInsert`메서드  (입력: commonService: CommonService, request: HttpServletRequest, commonMap: CommonMap, userInfo: Map<String, Object>, status: String)를 통해 cntntsHistInsert 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsHistInsert`

**REQ-440** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `preview`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 preview 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `preview`

**REQ-441** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cntntsFileUrlCopyPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 cntntsFileUrlCopyPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsFileUrlCopyPage`

**REQ-442** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cntntsFileSchPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 cntntsFileSchPage 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsFileSchPage`

**REQ-443** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `cntntsHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 cntntsHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `cntntsHistExcelDown`

**REQ-444** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `checkRecover`메서드  (입력: cntntsId: String, histSn: String, list: List<Map>)를 통해 checkRecover 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cm/web/CmCntntsController.java` - method `checkRecover`

**REQ-445** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CsCsnstController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - struct `CsCsnstController`

**REQ-446** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCsnstInfo`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCsnstInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `insertCsnstInfo`

**REQ-447** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCsnstList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 selectCsnstList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectCsnstList`

**REQ-448** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCsnstSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectCsnstSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectCsnstSmList`

**REQ-449** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectOpinionList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectOpinionList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/cs/web/CsCsnstController.java` - method `selectOpinionList`

**REQ-450** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DiDietController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - struct `DiDietController`

**REQ-451** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDietSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietSysList`

**REQ-452** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDietManage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietManage`

**REQ-453** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dietInsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 dietInsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `dietInsertPage`

**REQ-454** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDietInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `insertDietInfo`

**REQ-455** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDietInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietInfo`

**REQ-456** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietInfo`

**REQ-457** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dietTyUpdatePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 dietTyUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `dietTyUpdatePage`

**REQ-458** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDietTyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDietTyInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `insertDietTyInfo`

**REQ-459** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDietTyOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietTyOrdr`

**REQ-460** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDietTyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `updateDietTyInfo`

**REQ-461** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteDietInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `deleteDietInfo`

**REQ-462** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteDietAllInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `deleteDietAllInfo`

**REQ-463** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectDietList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/di/web/DiDietController.java` - method `selectDietList`

**REQ-464** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DmConfirmController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - struct `DmConfirmController`

**REQ-465** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dataConfirmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 dataConfirmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - method `dataConfirmList`

**REQ-466** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dataStdListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 dataStdListExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmConfirmController.java` - method `dataStdListExcelDownload`

**REQ-467** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DmDomnController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - struct `DmDomnController`

**REQ-468** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domainList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domainList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domainList`

**REQ-469** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnInsert`

**REQ-470** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnView`

**REQ-471** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 domnInsertAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnInsertAjax`

**REQ-472** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 domnDelAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnDelAjax`

**REQ-473** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnEngAbrvAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 domnEngAbrvAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnEngAbrvAjax`

**REQ-474** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 domnNmAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnNmAjax`

**REQ-475** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 domnListExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmDomnController.java` - method `domnListExcelDownload`

**REQ-476** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DmSnwdController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - struct `DmSnwdController`

**REQ-477** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `snwdList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 snwdList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdList`

**REQ-478** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnInsert`

**REQ-479** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 domnView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnView`

**REQ-480** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `snwdNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 snwdNmAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdNmAjax`

**REQ-481** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `snwdEngNmAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 snwdEngNmAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdEngNmAjax`

**REQ-482** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWordList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 selectWordList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `selectWordList`

**REQ-483** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 domnInsertAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnInsertAjax`

**REQ-484** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `snwdDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 snwdDelAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `snwdDelAjax`

**REQ-485** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 domnListExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmSnwdController.java` - method `domnListExcelDownload`

**REQ-486** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DmStdCodeController 타입을 정의하여 DmStdCodeController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - struct `DmStdCodeController`

**REQ-487** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 stdCodeList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeList`

**REQ-488** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeInsert`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 stdCodeInsert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeInsert`

**REQ-489** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `tbStdCodeView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 tbStdCodeView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `tbStdCodeView`

**REQ-490** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeInsertAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 stdCodeInsertAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeInsertAjax`

**REQ-491** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeDelAjax`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 stdCodeDelAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeDelAjax`

**REQ-492** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeEngAbrvAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 stdCodeEngAbrvAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeEngAbrvAjax`

**REQ-493** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `stdCodeListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 stdCodeListExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmStdCodeController.java` - method `stdCodeListExcelDownload`

**REQ-494** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DmTableController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - struct `DmTableController`

**REQ-495** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTableList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectTableList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `selectTableList`

**REQ-496** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTableInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 selectTableInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `selectTableInfo`

**REQ-497** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `codeViewPopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 codeViewPopup 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `codeViewPopup`

**REQ-498** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `tblListExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 tblListExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dm/web/DmTableController.java` - method `tblListExcelDownload`

**REQ-499** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DtDtaController 타입을 정의하여 DtDtaController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - struct `DtDtaController`

**REQ-500** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDtaSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaSysList`

**REQ-501** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectDtaList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaList`

**REQ-502** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDtaInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectDtaInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `selectDtaInfo`

**REQ-503** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDtaPage`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `updateDtaPage`

**REQ-504** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDtaPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDtaPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `insertDtaPage`

**REQ-505** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDtaInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `insertDtaInfo`

**REQ-506** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `updateDtaInfo`

**REQ-507** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteDtaInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/dt/web/DtDtaController.java` - method `deleteDtaInfo`

**REQ-508** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL GrGroupController 타입을 정의하여 GrGroupController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - struct `GrGroupController`

**REQ-509** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMGroupList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMGroupList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMGroupList`

**REQ-510** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectGroupSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupSmList`

**REQ-511** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectGroupSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupSmListCount`

**REQ-512** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertGroupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertGroupPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertGroupPage`

**REQ-513** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMGroupInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMGroupInfo`

**REQ-514** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `groupJoinPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 groupJoinPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `groupJoinPage`

**REQ-515** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMberGrplist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectMberGrplist`

**REQ-516** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGrplist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectAuthorGrplist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectAuthorGrplist`

**REQ-517** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNGrpMberlist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectNGrpMberlist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectNGrpMberlist`

**REQ-518** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMberGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertMberGrpInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertMberGrpInfo`

**REQ-519** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberGrpInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `deleteMberGrpInfo`

**REQ-520** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGroupNmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectGroupNmInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `selectGroupNmInfo`

**REQ-521** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertGroupInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `insertGroupInfo`

**REQ-522** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `updateGroupInfo`

**REQ-523** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteGroupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gr/web/GrGroupController.java` - method `deleteGroupInfo`

**REQ-524** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL GtGrtController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - struct `GtGrtController`

**REQ-525** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectGrtSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtSmList`

**REQ-526** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectGrtList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtList`

**REQ-527** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectGrtSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtSmListCount`

**REQ-528** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectGrtInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtInfo`

**REQ-529** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectGrtView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectGrtView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectGrtView`

**REQ-530** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertGrtPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertGrtPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `insertGrtPage`

**REQ-531** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertGrtInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `insertGrtInfo`

**REQ-532** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateGrtPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `updateGrtPage`

**REQ-533** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `updateGrtInfo`

**REQ-534** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteGrtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `deleteGrtInfo`

**REQ-535** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadGrtFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadGrtFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `downloadGrtFile`

**REQ-536** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteGrtFile`메서드  (입력: commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `deleteGrtFile`

**REQ-537** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/gt/web/GtGrtController.java` - method `selectTmplatView`

**REQ-538** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HcHelpCommentController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - struct `HcHelpCommentController`

**REQ-539** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectHpcmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcmList`

**REQ-540** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcmListPagingCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectHpcmListPagingCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcmListPagingCount`

**REQ-541** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVotePage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 insertVotePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `insertVotePage`

**REQ-542** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertHpcm 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `insertHpcm`

**REQ-543** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `infoHpcmPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 infoHpcmPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `infoHpcmPage`

**REQ-544** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHpcmPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `updateHpcmPage`

**REQ-545** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `updateHpcm`

**REQ-546** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `deleteHpcm`

**REQ-547** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap, hpcmSn)를 통해 selectHpcm 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectHpcm`

**REQ-548** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCommonHpcm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap, hpcmSn)를 통해 selectCommonHpcm 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hc/web/HcHelpCommentController.java` - method `selectCommonHpcm`

**REQ-549** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HiHmpgInfoController 타입을 정의하여 HiHmpgInfoController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - struct `HiHmpgInfoController`

**REQ-550** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHmpgInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectHmpgInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `selectHmpgInfo`

**REQ-551** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertHmpgInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertHmpgInfoPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `insertHmpgInfoPage`

**REQ-552** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `insertHmpgInfo`

**REQ-553** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `updateHmpgInfoPage`

**REQ-554** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `updateHmpgInfo`

**REQ-555** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteHmpgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hi/web/HiHmpgInfoController.java` - method `deleteHmpgInfo`

**REQ-556** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HmHistController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - struct `HmHistController`

**REQ-557** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `histMain`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest)를 통해 histMain 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `histMain`

**REQ-558** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectHistSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistSmList`

**REQ-559** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHistSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectHistSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistSmListCount`

**REQ-560** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHistList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model, sysId)를 통해 selectHistList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `selectHistList`

**REQ-561** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 insertHistInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `insertHistInfo`

**REQ-562** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `updateHistInfo`

**REQ-563** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteHistInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `deleteHistInfo`

**REQ-564** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelUploadPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 excelUploadPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUploadPage`

**REQ-565** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelUpload`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 excelUpload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUpload`

**REQ-566** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelUploadFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 excelUploadFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `excelUploadFile`

**REQ-567** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `histFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 histFileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/hm/web/HmHistController.java` - method `histFileUpload`

**REQ-568** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ImInsttController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - struct `ImInsttController`

**REQ-569** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 selectInsttList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttList`

**REQ-570** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectInsttListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttListCount`

**REQ-571** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 selectInsttInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttInfo`

**REQ-572** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `beforeInsertInstt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 beforeInsertInstt 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `beforeInsertInstt`

**REQ-573** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectInsttInfoChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectInsttInfoChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `selectInsttInfoChk`

**REQ-574** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 insertInsttInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `insertInsttInfo`

**REQ-575** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `updateInsttInfo`

**REQ-576** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `viewInsttUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 viewInsttUpdate 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `viewInsttUpdate`

**REQ-577** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteInsttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/im/web/ImInsttController.java` - method `deleteInsttInfo`

**REQ-578** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL InCpyrhtController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - struct `InCpyrhtController`

**REQ-579** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCpyrhtSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `selectCpyrhtSysList`

**REQ-580** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectCpyrhtList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `selectCpyrhtList`

**REQ-581** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `updateCpyrhtInfo`

**REQ-582** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCpyrhtInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `insertCpyrhtInfo`

**REQ-583** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteCpyrhtInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InCpyrhtController.java` - method `deleteCpyrhtInfo`

**REQ-584** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL InIndvdlController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - struct `InIndvdlController`

**REQ-585** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectIndvdlSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlSysList`

**REQ-586** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectIndvdlInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlInfo`

**REQ-587** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertIndvdlInfoPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlInfoPage`

**REQ-588** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectIndvdlCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `selectIndvdlCount`

**REQ-589** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertIndvdlInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlInfo`

**REQ-590** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateProvdInfo`

**REQ-591** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteProvdInfo`

**REQ-592** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertProvdInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertProvdInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertProvdInfo`

**REQ-593** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateCnsgnSnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateCnsgnSnInfo`

**REQ-594** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCnsgnSnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCnsgnSnInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertCnsgnSnInfo`

**REQ-595** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteCnsgnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteCnsgnInfo`

**REQ-596** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateDeptInfo`

**REQ-597** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertDeptInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertDeptInfo`

**REQ-598** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteIndvdlDeptInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteIndvdlDeptInfo`

**REQ-599** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateIndvdlFileInfo`

**REQ-600** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertIndvdlFileInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `insertIndvdlFileInfo`

**REQ-601** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteIndvdlFileInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteIndvdlFileInfo`

**REQ-602** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadIndvdlFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadIndvdlFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `downloadIndvdlFile`

**REQ-603** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `updateIndvdlInfo`

**REQ-604** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllIndvdlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InIndvdlController.java` - method `deleteAllIndvdlInfo`

**REQ-605** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL InVidoperController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - struct `InVidoperController`

**REQ-606** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVidoperSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperSysList`

**REQ-607** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectVidoperInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperInfo`

**REQ-608** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertvidoperInfoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertvidoperInfoPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertvidoperInfoPage`

**REQ-609** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVidoperCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVidoperCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `selectVidoperCount`

**REQ-610** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertVidoperInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperInfo`

**REQ-611** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperInfo`

**REQ-612** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperInstlInfo`

**REQ-613** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertVidoperInstlInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperInstlInfo`

**REQ-614** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteVidoperInstlInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteVidoperInstlInfo`

**REQ-615** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `updateVidoperCstdyInfo`

**REQ-616** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertVidoperCstdyInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `insertVidoperCstdyInfo`

**REQ-617** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteVidoperCstdyInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteVidoperCstdyInfo`

**REQ-618** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllVidoperInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/in/web/InVidoperController.java` - method `deleteAllVidoperInfo`

**REQ-619** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL JoJobShareController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - struct `JoJobShareController`

**REQ-620** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobShareList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareList`

**REQ-621** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectJobSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobSmList`

**REQ-622** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobSmListCount`

**REQ-623** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobShareView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareView`

**REQ-624** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobTypePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobTypePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobTypePage`

**REQ-625** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateJobType`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobType`

**REQ-626** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSymbolTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectSchulSymbolTmplatView`

**REQ-627** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobShareInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareInfo`

**REQ-628** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectJobShareOrder`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectJobShareOrder 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `selectJobShareOrder`

**REQ-629** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertJobShareInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobShareInfo`

**REQ-630** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertJobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertJobChrgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobChrgInfo`

**REQ-631** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateJobOfcpsInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobOfcpsInfo`

**REQ-632** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateJobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobChrgInfo`

**REQ-633** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateJobShareOrder`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobShareOrder`

**REQ-634** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateJobChrgOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `updateJobChrgOrdr`

**REQ-635** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deletejobChrgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `deletejobChrgInfo`

**REQ-636** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteJobShareInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `deleteJobShareInfo`

**REQ-637** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAllJobSharePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAllJobSharePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertAllJobSharePage`

**REQ-638** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadJobShareFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadJobShareFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `downloadJobShareFile`

**REQ-639** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertJobShareAll`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertJobShareAll 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `insertJobShareAll`

**REQ-640** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `jobFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 jobFileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `jobFileUpload`

**REQ-641** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 xlsxToList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/jo/web/JoJobShareController.java` - method `xlsxToList`

**REQ-642** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL lmLocationController 타입을 정의하여 lmLocationController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - struct `lmLocationController`

**REQ-643** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectLocationSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationSmList`

**REQ-644** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectLocationList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationList`

**REQ-645** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectLocationSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationSmListCount`

**REQ-646** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `locationMapView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, sysID)를 통해 locationMapView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `locationMapView`

**REQ-647** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectLocationInfo`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectLocationInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `selectLocationInfo`

**REQ-648** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertLocationPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertLocationPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `insertLocationPage`

**REQ-649** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertLocation 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `insertLocation`

**REQ-650** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateLocationPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `updateLocationPage`

**REQ-651** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `updateLocation`

**REQ-652** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteLocation`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/lm/web/lmLocationController.java` - method `deleteLocation`

**REQ-653** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MbMberHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - struct `MbMberHistController`

**REQ-654** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHistSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMberHistSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHistSysList`

**REQ-655** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHistSysListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberHistSysListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHistSysListCount`

**REQ-656** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberHist 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `selectMberHist`

**REQ-657** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 mberHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `mberHistExcelDown`

**REQ-658** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `typeCheck`메서드  (입력: type: String)를 통해 typeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `typeCheck`

**REQ-659** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mb/web/MbMberHistController.java` - method `mberTypeCheck`

**REQ-660** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MhMenuHistController 타입을 정의하여 MhMenuHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - struct `MhMenuHistController`

**REQ-661** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMhList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhList`

**REQ-662** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhHeaderInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMhHeaderInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhHeaderInfo`

**REQ-663** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMhSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhSmList`

**REQ-664** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMhSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhSmListCount`

**REQ-665** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhUpdateList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMhUpdateList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhUpdateList`

**REQ-666** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMhInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMhInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `selectMhInfo`

**REQ-667** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `updateMenuRecovryInfo`

**REQ-668** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteMenuRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `deleteMenuRecovryInfo`

**REQ-669** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, type)를 통해 menuHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `menuHistExcelDown`

**REQ-670** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mh/web/MhMenuHistController.java` - method `mberTypeCheck`

**REQ-671** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MmMberController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - struct `MmMberController`

**REQ-672** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberSysList`

**REQ-673** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectMberTab 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberTab`

**REQ-674** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMasterMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectMasterMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMasterMberList`

**REQ-675** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberList`

**REQ-676** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAllMberList`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectAllMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAllMberList`

**REQ-677** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberInstt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberInstt 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberInstt`

**REQ-678** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberBaseInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectMberBaseInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberBaseInfo`

**REQ-679** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectMberInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectMberInfo`

**REQ-680** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `loginCntReset`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 loginCntReset 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `loginCntReset`

**REQ-681** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `secsnMberInfo`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 secsnMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `secsnMberInfo`

**REQ-682** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberInfo`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, model: Model)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `deleteMberInfo`

**REQ-683** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMberAjaxInfoToCK`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberAjaxInfoToCK`

**REQ-684** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMberAjaxInfo`메서드  (입력: updateType, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberAjaxInfo`

**REQ-685** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorGiveList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectAuthorGiveList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAuthorGiveList`

**REQ-686** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMberList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectAuthorMberList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `selectAuthorMberList`

**REQ-687** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initlPasswordInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `initlPasswordInfo`

**REQ-688** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberConfmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 mberConfmInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `mberConfmInfo`

**REQ-689** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMberConfm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `updateMberConfm`

**REQ-690** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCreateMberPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 insertCreateMberPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `insertCreateMberPage`

**REQ-691** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCreateMberInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCreateMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mm/web/MmMberController.java` - method `insertCreateMberInfo`

**REQ-692** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MnMenuController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - struct `MnMenuController`

**REQ-693** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, paramMap: CommonMap)를 통해 selectMenuList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuList`

**REQ-694** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuView`메서드  (입력: request: HttpServletRequest, model: Model, paramMap: CommonMap)를 통해 menuView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `menuView`

**REQ-695** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuSortOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuSortOrdr`

**REQ-696** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuPreInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 selectMenuPreInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuPreInfo`

**REQ-697** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteMenuInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `deleteMenuInfo`

**REQ-698** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMenuPage`메서드  (입력: commonMap: CommonMap, model: Model, response: HttpServletResponse)를 통해 insertMenuPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `insertMenuPage`

**REQ-699** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMenuInfo`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, request: HttpServletRequest)를 통해 insertMenuInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `insertMenuInfo`

**REQ-700** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuPage`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap, model: Model)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuPage`

**REQ-701** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateMenuInfoAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateMenuInfoAjax`

**REQ-702** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMenuListAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuListAjax`

**REQ-703** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateHmpgMenu`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `updateHmpgMenu`

**REQ-704** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuDetail`메서드  (입력: selectType, model: Model, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMenuDetail 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `selectMenuDetail`

**REQ-705** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuAccess`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap)를 통해 menuAccess 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mn/web/MnMenuController.java` - method `menuAccess`

**REQ-706** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MpMphrController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - struct `MpMphrController`

**REQ-707** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMphList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMphList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphList`

**REQ-708** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMphSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMphSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphSmList`

**REQ-709** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMphSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMphSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `selectMphSmListCount`

**REQ-710** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mphHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 mphHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `mphHistExcelDown`

**REQ-711** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberTypeCheck`메서드  (입력: type: String, list: List<Map<String,Object>>)를 통해 mberTypeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/mp/web/MpMphrController.java` - method `mberTypeCheck`

**REQ-712** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL NhNttAnHistController 타입을 정의하여 NhNttAnHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttAnHistController.java` - struct `NhNttAnHistController`

**REQ-713** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNahList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectNahList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttAnHistController.java` - method `selectNahList`

**REQ-714** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL NhNttHistController 타입을 정의하여 NhNttHistController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - struct `NhNttHistController`

**REQ-715** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNhList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectNhList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhList`

**REQ-716** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNhSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectNhSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhSmList`

**REQ-717** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNhSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectNhSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `selectNhSmListCount`

**REQ-718** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nhNttHistExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 nhNttHistExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `nhNttHistExcelDown`

**REQ-719** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `typeCheck`메서드  (입력: type: String)를 통해 typeCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nh/web/NhNttHistController.java` - method `typeCheck`

**REQ-720** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL NtNttsTotalController 타입을 정의하고, 필수 필드 [globalsProperties]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - struct `NtNttsTotalController`

**REQ-721** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttTotalSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectNttTotalSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectNttTotalSmList`

**REQ-722** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttTotalList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectNttTotalList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectNttTotalList`

**REQ-723** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMovePopup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMovePopup 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectMovePopup`

**REQ-724** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMoveList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectMoveList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectMoveList`

**REQ-725** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nttsHideUpdatePage`메서드  (입력: response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 nttsHideUpdatePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `nttsHideUpdatePage`

**REQ-726** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nttsHideUpdate`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 nttsHideUpdate 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `nttsHideUpdate`

**REQ-727** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttDtrnPage`메서드  (입력: response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `updateNttDtrnPage`

**REQ-728** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deletenttTotalInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `deletenttTotalInfo`

**REQ-729** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectExcelFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectExcelFileList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `selectExcelFileList`

**REQ-730** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileCopy`메서드  (입력: inFileName: String, outFileName: String)를 통해 fileCopy 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `fileCopy`

**REQ-731** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `tarFile_OldFolderDel`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `tarFile_OldFolderDel`

**REQ-732** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `subDirListDel`메서드  (입력: path: String)를 통해 subDirListDel 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `subDirListDel`

**REQ-733** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `chageBbsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 chageBbsList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/nt/web/NtNttsTotalController.java` - method `chageBbsList`

**REQ-734** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL PhPrmotController 타입을 정의하여 PhPrmotController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - struct `PhPrmotController`

**REQ-735** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectHmpgPrmotList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, commonMap: CommonMap)를 통해 selectHmpgPrmotList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectHmpgPrmotList`

**REQ-736** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPrmotList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPrmotList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectPrmotList`

**REQ-737** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPhHeaderInfo`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `selectPhHeaderInfo`

**REQ-738** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePrmotInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updatePrmotInfo`

**REQ-739** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateAllPrmotInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updateAllPrmotInfo`

**REQ-740** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePrmotRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ph/web/PhPrmotController.java` - method `updatePrmotRecovryInfo`

**REQ-741** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL PmPopupController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - struct `PmPopupController`

**REQ-742** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPopupSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupSysList`

**REQ-743** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPopupList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupList`

**REQ-744** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupTab`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectPopupTab 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupTab`

**REQ-745** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertPopupPage`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 insertPopupPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertPopupPage`

**REQ-746** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertPopupInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertPopupInfo`

**REQ-747** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPopupInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupInfo`

**REQ-748** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupPage`

**REQ-749** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupInfo`

**REQ-750** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupOrdrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupOrdrPage`

**REQ-751** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `updtPopCallPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 updtPopCallPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updtPopCallPage`

**REQ-752** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `updtPopCallInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 updtPopCallInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updtPopCallInfo`

**REQ-753** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePopupOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `updatePopupOrdr`

**REQ-754** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deletePopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `deletePopupInfo`

**REQ-755** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopupCnrsList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPopupCnrsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopupCnrsList`

**REQ-756** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsPopupPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCnrsPopupPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertCnrsPopupPage`

**REQ-757** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCnrsPopupInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCnrsPopupInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `insertCnrsPopupInfo`

**REQ-758** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPopInsttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPopInsttList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `selectPopInsttList`

**REQ-759** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `popupFileCopyFunction`메서드  (입력: paraFromFile: String, paraCopyFile: String)를 통해 popupFileCopyFunction 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `popupFileCopyFunction`

**REQ-760** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `popupAdminChk`메서드  (입력: userInfo: Map<String, Object>, sysId: String, manageList: List<Map<String, Object>>, allAt: String)를 통해 popupAdminChk 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pm/web/PmPopupController.java` - method `popupAdminChk`

**REQ-761** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL PnPresnatnController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - struct `PnPresnatnController`

**REQ-762** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnMainList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectPresnatnMainList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnMainList`

**REQ-763** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSmMainList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectPresnatnSmMainList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSmMainList`

**REQ-764** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectPresnatnSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSmListCount`

**REQ-765** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnHmpgList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 selectPresnatnHmpgList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnHmpgList`

**REQ-766** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertPresnatnPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, type)를 통해 insertPresnatnPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `insertPresnatnPage`

**REQ-767** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `typePresnatnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, type)를 통해 typePresnatnInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `typePresnatnInfo`

**REQ-768** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSrchPage`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 selectPresnatnSrchPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSrchPage`

**REQ-769** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPresnatnSrchList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 selectPresnatnSrchList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `selectPresnatnSrchList`

**REQ-770** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deletePresnatnResultList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `deletePresnatnResultList`

**REQ-771** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `uploadPresnatnResultPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 uploadPresnatnResultPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `uploadPresnatnResultPage`

**REQ-772** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `presnatnResultViewPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 presnatnResultViewPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `presnatnResultViewPage`

**REQ-773** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `dwldPresnatnInfoToExcel`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 dwldPresnatnInfoToExcel 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `dwldPresnatnInfoToExcel`

**REQ-774** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `uploadPresnatnResultList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 uploadPresnatnResultList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `uploadPresnatnResultList`

**REQ-775** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `presnatnFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map<String, Object>)를 통해 presnatnFileUpload 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `presnatnFileUpload`

**REQ-776** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelToList`메서드  (입력: response: HttpServletResponse, filePath: String, inqireCnt: int, presnatnCnt: int)를 통해 excelToList 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/pn/web/PnPresnatnController.java` - method `excelToList`

**REQ-777** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QmQrController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - struct `QmQrController`

**REQ-778** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQrCodeSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeSysList`

**REQ-779** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeList`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectQrCodeList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeList`

**REQ-780** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQrCodePage`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 insertQrCodePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `insertQrCodePage`

**REQ-781** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `modifyQrCodeInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, action)를 통해 modifyQrCodeInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `modifyQrCodeInfo`

**REQ-782** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrCodeInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectQrCodeInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `selectQrCodeInfo`

**REQ-783** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `qrCodeDownload`메서드  (입력: commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 qrCodeDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `qrCodeDownload`

**REQ-784** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `makeQrCode`메서드  (입력: commonMap: CommonMap)를 통해 makeQrCode 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qm/web/QmQrController.java` - method `makeQrCode`

**REQ-785** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QNMasterController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - struct `QNMasterController`

**REQ-786** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `list`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 list 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `list`

**REQ-787** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insert`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insert 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `insert`

**REQ-788** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `modify`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 modify 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `modify`

**REQ-789** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `delete`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `delete`

**REQ-790** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `save`메서드  (입력: sysID, mre: MultipartHttpServletRequest, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 데이터를 저장해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `save`

**REQ-791** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `view`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 view 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `view`

**REQ-792** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `userList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 userList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `userList`

**REQ-793** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `userView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 userView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `userView`

**REQ-794** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resSave`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resSave 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resSave`

**REQ-795** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `result`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 result 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `result`

**REQ-796** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resultList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resultList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultList`

**REQ-797** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resultView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resultView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultView`

**REQ-798** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `main`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, session: HttpSession)를 통해 main 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `main`

**REQ-799** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resultExcel`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 resultExcel 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `resultExcel`

**REQ-800** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `logout`

**REQ-801** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDomain`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qn/web/QNMasterController.java` - method `getDomain`

**REQ-802** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QsQestnrController 타입을 정의하여 QsQestnrController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - struct `QsQestnrController`

**REQ-803** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQestnrList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQestnrList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQestnrList`

**REQ-804** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQestnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQestnrPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQestnrPage`

**REQ-805** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQestnrInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQestnrInfo`

**REQ-806** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQesitmInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQesitmInfo`

**REQ-807** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQestnrInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQestnrInfo`

**REQ-808** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQestnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQestnrPage`

**REQ-809** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addQesitm`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 추가해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `addQesitm`

**REQ-810** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQiemList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectQiemList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `selectQiemList`

**REQ-811** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQesitmInfo`

**REQ-812** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQiemInfo`

**REQ-813** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `updateQestnrInfo`

**REQ-814** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQiemInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `insertQiemInfo`

**REQ-815** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQesitmInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteQesitmInfo`

**REQ-816** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSingleQiemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteSingleQiemInfo`

**REQ-817** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQestnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQestnrController.java` - method `deleteQestnrInfo`

**REQ-818** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QsQustnrController 타입을 정의하여 QsQustnrController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - struct `QsQustnrController`

**REQ-819** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQustnrSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrSysList`

**REQ-820** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQustnrList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrList`

**REQ-821** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQustnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQustnrPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `insertQustnrPage`

**REQ-822** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertQustnrInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `insertQustnrInfo`

**REQ-823** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `deleteQustnrInfo`

**REQ-824** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `updateQustnrInfo`

**REQ-825** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQustnrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQustnrInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQustnrInfo`

**REQ-826** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQustnrPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `updateQustnrPage`

**REQ-827** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQetcList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectQetcList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qs/web/QsQustnrController.java` - method `selectQetcList`

**REQ-828** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QuQuickController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - struct `QuQuickController`

**REQ-829** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickList`메서드  (입력: model: ModelMap, request: HttpServletRequest, commonMap: CommonMap)를 통해 selectQuickList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickList`

**REQ-830** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickSmList`메서드  (입력: model: ModelMap, request: HttpServletRequest, commonMap: CommonMap, response: HttpServletResponse)를 통해 selectQuickSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickSmList`

**REQ-831** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 insertQuickInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `insertQuickInfo`

**REQ-832** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `updateQuickInfo`

**REQ-833** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQuickSrchCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectQuickSrchCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectQuickSrchCount`

**REQ-834** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuickOrdr`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `updateQuickOrdr`

**REQ-835** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectReplaceQuickList`메서드  (입력: model: ModelMap, commonMap: CommonMap)를 통해 selectReplaceQuickList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `selectReplaceQuickList`

**REQ-836** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuickInfo`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/qu/web/QuQuickController.java` - method `deleteQuickInfo`

**REQ-837** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL RmReqstController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - struct `RmReqstController`

**REQ-838** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `main`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 main 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `main`

**REQ-839** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectReqstSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectReqstSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `selectReqstSmList`

**REQ-840** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectReqstSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectReqstSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `selectReqstSmListCount`

**REQ-841** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 insertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `insertPage`

**REQ-842** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `viewPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 viewPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `viewPage`

**REQ-843** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `updatePage`

**REQ-844** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `reqstModify`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId, type)를 통해 reqstModify 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `reqstModify`

**REQ-845** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertReqstMberInfo`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 insertReqstMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `insertReqstMberInfo`

**REQ-846** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteReqstMberInfo`메서드  (입력: model: Model, paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse, sysId)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `deleteReqstMberInfo`

**REQ-847** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberModify`메서드  (입력: model: Model, paramMap: CommonMap, response: HttpServletResponse, sysId, type)를 통해 mberModify 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `mberModify`

**REQ-848** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateReqstConfm`메서드  (입력: paramMap: CommonMap, response: HttpServletResponse, request: HttpServletRequest, act)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `updateReqstConfm`

**REQ-849** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `sttusPage`메서드  (입력: model: Model, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId)를 통해 sttusPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `sttusPage`

**REQ-850** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `reqstExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, paramMap: CommonMap, sysId)를 통해 reqstExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/rm/web/RmReqstController.java` - method `reqstExcelDownload`

**REQ-851** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ScSchedulController 타입을 정의하여 ScSchedulController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - struct `ScSchedulController`

**REQ-852** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchdulSysList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchdulSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchdulSysList`

**REQ-853** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchdulManage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchdulManage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchdulManage`

**REQ-854** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `schdulInsertPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulInsertPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `schdulInsertPage`

**REQ-855** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchudulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchudulInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchudulInfo`

**REQ-856** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchdulInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `insertSchdulInfo`

**REQ-857** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `updateSchdulInfo`

**REQ-858** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchdulInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `deleteSchdulInfo`

**REQ-859** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchduList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectSchduList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectSchduList`

**REQ-860** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMainSchduList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMainSchduList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sc/web/ScSchedulController.java` - method `selectMainSchduList`

**REQ-861** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SmDataManageController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - struct `SmDataManageController`

**REQ-862** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDataManageSysList`메서드  (입력: type, request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectDataManageSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDataManageSysList`

**REQ-863** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDataManageList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 selectDataManageList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDataManageList`

**REQ-864** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateRecovryInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `updateRecovryInfo`

**REQ-865** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDatamanageInfo`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectDatamanageInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmDataManageController.java` - method `selectDatamanageInfo`

**REQ-866** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SmSysController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - struct `SmSysController`

**REQ-867** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSmSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 selectSmSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSmSysList`

**REQ-868** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 selectSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysList`

**REQ-869** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSysInfo`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 selectSysInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysInfo`

**REQ-870** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSysPage`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysPage`

**REQ-871** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSysInfoPage`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 insertSysInfoPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysInfoPage`

**REQ-872** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSysIdDup`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectSysIdDup 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `selectSysIdDup`

**REQ-873** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysInfo`

**REQ-874** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertSysDomainInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysDomainInfo`

**REQ-875** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysDomainInfo`

**REQ-876** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSysDomainInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteSysDomainInfo`

**REQ-877** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertSysInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `insertSysInfo`

**REQ-878** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSysTmplat`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `updateSysTmplat`

**REQ-879** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSysInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteSysInfo`

**REQ-880** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFilesCntsChg`메서드  (입력: fromFileName: File, copyFileName: File, tempID: String, sysId: String)를 통해 copyDirectoryFilesCntsChg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `copyDirectoryFilesCntsChg`

**REQ-881** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFiles`메서드  (입력: fromFileName: File, copyFileName: File)를 통해 copyDirectoryFiles 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `copyDirectoryFiles`

**REQ-882** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileRoleBack`메서드  (입력: sysId: String)를 통해 fileRoleBack 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `fileRoleBack`

**REQ-883** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteFiles`메서드  (입력: fileNM: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSysController.java` - method `deleteFiles`

**REQ-884** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SmSystemInfoController 타입을 정의하여 SmSystemInfoController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSystemInfoController.java` - struct `SmSystemInfoController`

**REQ-885** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSystemInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectSystemInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/sm/web/SmSystemInfoController.java` - method `selectSystemInfo`

**REQ-886** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SsSchulSongController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - struct `SsSchulSongController`

**REQ-887** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectSchulSongList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongList`

**REQ-888** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectSchulSongSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongSmList`

**REQ-889** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSongSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongSmListCount`

**REQ-890** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadSchulSongFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadSchulSongFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `downloadSchulSongFile`

**REQ-891** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSongInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongInfo`

**REQ-892** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSongView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSongView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `selectSchulSongView`

**REQ-893** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchulSongPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `insertSchulSongPage`

**REQ-894** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchulSong 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `insertSchulSong`

**REQ-895** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `updateSchulSongPage`

**REQ-896** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `updateSchulSong`

**REQ-897** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `deleteSchulSong`

**REQ-898** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSongFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSongController.java` - method `deleteSchulSongFile`

**REQ-899** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SsSchulSymbolController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - struct `SsSchulSymbolController`

**REQ-900** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectSchulSymbolList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolList`

**REQ-901** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectSchulSymbolSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolSmList`

**REQ-902** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSymbolSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolSmListCount`

**REQ-903** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSymbolInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolInfo`

**REQ-904** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSongSymbolInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSongSymbolInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSongSymbolInfo`

**REQ-905** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSymbolPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchulSymbolPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `insertSchulSymbolPage`

**REQ-906** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchulSymbol 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `insertSchulSymbol`

**REQ-907** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSymbolPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `updateSchulSymbolPage`

**REQ-908** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `updateSchulSymbol`

**REQ-909** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSymbol`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `deleteSchulSymbol`

**REQ-910** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSymbolFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `deleteSchulSymbolFile`

**REQ-911** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadSchulSymbolFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadSchulSymbolFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `downloadSchulSymbolFile`

**REQ-912** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSchulSymbolTmplatView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSchulSymbolTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/ss/web/SsSchulSymbolController.java` - method `selectSchulSymbolTmplatView`

**REQ-913** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL StMberAccesController 타입을 정의하여 StMberAccesController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - struct `StMberAccesController`

**REQ-914** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberAccesList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesList`

**REQ-915** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMberAccesSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmList`

**REQ-916** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberAccesSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmListCount`

**REQ-917** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesStat`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 selectMberAccesStat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesStat`

**REQ-918** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberChartInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMberChartInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberChartInfo`

**REQ-919** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectVisitCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectVisitCount`

**REQ-920** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitYearCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectVisitYearCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectVisitYearCount`

**REQ-921** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmStat`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMberAccesSmStat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmStat`

**REQ-922** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberAccesSmStatCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMberAccesSmStatCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `selectMberAccesSmStatCount`

**REQ-923** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 mberAccesExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesExcelDown`

**REQ-924** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesStatExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 mberAccesStatExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesStatExcelDownload`

**REQ-925** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mberAccesStatMonthExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 mberAccesStatMonthExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMberAccesController.java` - method `mberAccesStatMonthExcelDownload`

**REQ-926** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL StMenuController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - struct `StMenuController`

**REQ-927** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuView`메서드  (입력: commonMap: CommonMap, model: Model, request: HttpServletRequest)를 통해 menuView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `menuView`

**REQ-928** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectVisitSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectVisitSmList`

**REQ-929** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVoteSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectVoteSmListCount`

**REQ-930** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuYearSortCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMenuYearSortCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectMenuYearSortCount`

**REQ-931** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMenuDetailCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMenuDetailCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `selectMenuDetailCount`

**REQ-932** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `visitExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 visitExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMenuController.java` - method `visitExcelDownload`

**REQ-933** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL StMngrAccesController 타입을 정의하여 StMngrAccesController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - struct `StMngrAccesController`

**REQ-934** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMngrAccesList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesList`

**REQ-935** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesSmList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 selectMngrAccesSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesSmList`

**REQ-936** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectMngrAccesSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesSmListCount`

**REQ-937** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMngrAccesInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertMngrAccesInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `insertMngrAccesInfo`

**REQ-938** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMngrAccesCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesCount`

**REQ-939** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMngrAccesListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMngrAccesListAjax 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectMngrAccesListAjax`

**REQ-940** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectAuthorMngrInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectAuthorMngrInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `selectAuthorMngrInfo`

**REQ-941** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mngrAccesExcelDown`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 mngrAccesExcelDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StMngrAccesController.java` - method `mngrAccesExcelDown`

**REQ-942** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL StVisitController 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - struct `StVisitController`

**REQ-943** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `visitView`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: Model)를 통해 visitView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitView`

**REQ-944** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectVisitSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitSmList`

**REQ-945** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVisitSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitSmListCount`

**REQ-946** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `visitAjaxView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 visitAjaxView 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitAjaxView`

**REQ-947** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectVisitCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitCount`

**REQ-948** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitYearCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectVisitYearCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitYearCount`

**REQ-949** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `visitYearExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 visitYearExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitYearExcelDownload`

**REQ-950** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `visitExcelDownload`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap)를 통해 visitExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `visitExcelDownload`

**REQ-951** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVisitTodayToal`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId, model: ModelMap)를 통해 selectVisitTodayToal 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/st/web/StVisitController.java` - method `selectVisitTodayToal`

**REQ-952** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL TmTmplatController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - struct `TmTmplatController`

**REQ-953** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectTmplatList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `selectTmplatList`

**REQ-954** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createTmplatPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `createTmplatPage`

**REQ-955** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excuteTmplatInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, type)를 통해 excuteTmplatInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `excuteTmplatInfo`

**REQ-956** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectTmplatListAjax`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectTmplatListAjax 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `selectTmplatListAjax`

**REQ-957** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadTmpImg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadTmpImg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `downloadTmpImg`

**REQ-958** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `previewTmplat`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 previewTmplat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `previewTmplat`

**REQ-959** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `previewSubTmplat`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 previewSubTmplat 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `previewSubTmplat`

**REQ-960** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `copyDirectoryFilesCntsChg`메서드  (입력: fromFileName: File, copyFileName: File, tempID: String)를 통해 copyDirectoryFilesCntsChg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `copyDirectoryFilesCntsChg`

**REQ-961** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteTmplatImgFile`메서드  (입력: commonMap: CommonMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `deleteTmplatImgFile`

**REQ-962** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `uploadTmplatImgFile`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, paramMap: CommonMap, tmplatId: String)를 통해 uploadTmplatImgFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/tm/web/TmTmplatController.java` - method `uploadTmplatImgFile`

**REQ-963** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL VmVoteController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - struct `VmVoteController`

**REQ-964** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectVoteList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteList`

**REQ-965** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmList`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectVoteSmList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteSmList`

**REQ-966** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteSmListCount`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVoteSmListCount 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteSmListCount`

**REQ-967** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteListPagingCount2`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVoteListPagingCount2 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `selectVoteListPagingCount2`

**REQ-968** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVotePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 insertVotePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `insertVotePage`

**REQ-969** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `viewVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 viewVote 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `viewVote`

**REQ-970** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateVotePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `updateVotePage`

**REQ-971** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `updateVote`

**REQ-972** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertVote 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `insertVote`

**REQ-973** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `deleteVote`

**REQ-974** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `copyVote`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 copyVote 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `copyVote`

**REQ-975** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadVoteFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteFile`

**REQ-976** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteListFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadVoteListFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteListFile`

**REQ-977** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `voteFileUpload`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, SSuserInfo: Map)를 통해 voteFileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `voteFileUpload`

**REQ-978** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String)를 통해 xlsxToList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `xlsxToList`

**REQ-979** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadVoteResult`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 downloadVoteResult 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/vm/web/VmVoteController.java` - method `downloadVoteResult`

**REQ-980** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL WmWidgController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - struct `WmWidgController`

**REQ-981** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectWidg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidg`

**REQ-982** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertWidg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `insertWidg`

**REQ-983** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `updateWidg`

**REQ-984** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHtml`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 selectWidgHtml 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgHtml`

**REQ-985** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgApi`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap, sysId)를 통해 selectWidgApi 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgApi`

**REQ-986** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteWidgData`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `deleteWidgData`

**REQ-987** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `uploadImage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 uploadImage 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `uploadImage`

**REQ-988** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteImage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `deleteImage`

**REQ-989** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgDataList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysId, model: ModelMap)를 통해 selectWidgDataList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectWidgDataList`

**REQ-990** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSimpleSvList`메서드  (입력: sysId, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectSimpleSvList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgController.java` - method `selectSimpleSvList`

**REQ-991** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL WmWidgHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - struct `WmWidgHistController`

**REQ-992** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHistList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectWidgHistList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `selectWidgHistList`

**REQ-993** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertWidgHist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `insertWidgHist`

**REQ-994** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteAllWidg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `deleteAllWidg`

**REQ-995** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgHistController.java` - method `updateWidgHist`

**REQ-996** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL WmWidgImgController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - struct `WmWidgImgController`

**REQ-997** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgImgFileList`메서드  (입력: model: ModelMap, commonMap: CommonMap, request: HttpServletRequest)를 통해 selectWidgImgFileList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `selectWidgImgFileList`

**REQ-998** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `widgIconTypePage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: Model, commonMap: CommonMap, type)를 통해 widgIconTypePage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `widgIconTypePage`

**REQ-999** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `typeWidgIconInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap, type)를 통해 typeWidgIconInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `typeWidgIconInfo`

**REQ-1000** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `uploadWidgIconImgFile`메서드  (입력: request: HttpServletRequest, multipartReq: MultipartRequest, commonMap: CommonMap, tmplatId: String)를 통해 uploadWidgIconImgFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/ap/wm/web/WmWidgImgController.java` - method `uploadWidgIconImgFile`

**REQ-1001** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CntntsFileManageController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - struct `CntntsFileManageController`

**REQ-1002** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSysList`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 selectSysList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `selectSysList`

**REQ-1003** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCntntsFileList`메서드  (입력: model: ModelMap, commonMap: CommonMap, request: HttpServletRequest)를 통해 selectCntntsFileList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `selectCntntsFileList`

**REQ-1004** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCntntsFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 insertCntntsFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `insertCntntsFile`

**REQ-1005** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteCntntsFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cf/web/CntntsFileManageController.java` - method `deleteCntntsFile`

**REQ-1006** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CvChCntntsController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - struct `CvChCntntsController`

**REQ-1007** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChBbsList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChBbsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChBbsList`

**REQ-1008** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChBbsInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChBbsInfo`

**REQ-1009** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertChBbsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertChBbsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChBbsPage`

**REQ-1010** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertChBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertChBbsInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChBbsInfo`

**REQ-1011** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChBbsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChBbsPage`

**REQ-1012** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateBbsInfo`

**REQ-1013** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteBbsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `deleteBbsInfo`

**REQ-1014** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChIrInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChIrInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChIrInfo`

**REQ-1015** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChIrView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChIrView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChIrView`

**REQ-1016** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChIrInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChIrInfo`

**REQ-1017** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChSchdulInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChSchdulInfo`

**REQ-1018** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChSchdulView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChSchdulView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChSchdulView`

**REQ-1019** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertChSchdulInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `insertChSchdulInfo`

**REQ-1020** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChSchdulInfo`

**REQ-1021** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteChSchdulInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `deleteChSchdulInfo`

**REQ-1022** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChVoteInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChVoteInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChVoteInfo`

**REQ-1023** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChVote`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `updateChVote`

**REQ-1024** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `voteCompt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 voteCompt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `voteCompt`

**REQ-1025** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChVoteView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChVoteView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChCntntsController.java` - method `selectChVoteView`

**REQ-1026** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CvChMangeController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - struct `CvChMangeController`

**REQ-1027** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChInfo`

**REQ-1028** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChBaseInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChBaseInfo`

**REQ-1029** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChOperPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChOperPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChOperPage`

**REQ-1030** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChOperAt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChOperAt`

**REQ-1031** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChScrinInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChScrinInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `selectChScrinInfo`

**REQ-1032** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChTmplatInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChTmplatInfo`

**REQ-1033** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChImgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChImgInfo`

**REQ-1034** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteChImgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `deleteChImgInfo`

**REQ-1035** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChBbsLoInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMangeController.java` - method `updateChBbsLoInfo`

**REQ-1036** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CvChMberController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - struct `CvChMberController`

**REQ-1037** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChMberList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChMberList`

**REQ-1038** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChMberInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChMberInfo`

**REQ-1039** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertChMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `insertChMberInfo`

**REQ-1040** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertClasMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `insertClasMberInfo`

**REQ-1041** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChmConfmAtInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `updateChmConfmAtInfo`

**REQ-1042** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteChMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `deleteChMberInfo`

**REQ-1043** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChAuthorInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChAuthorInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChAuthorInfo`

**REQ-1044** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChAuthorInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `updateChAuthorInfo`

**REQ-1045** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSrchMberList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSrchMberList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectSrchMberList`

**REQ-1046** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChAdminInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChAdminInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChMberController.java` - method `selectChAdminInfo`

**REQ-1047** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CvChViewController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - struct `CvChViewController`

**REQ-1048** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectChViewList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectChViewList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectChViewList`

**REQ-1049** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertClasHmpgPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertClasHmpgPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `insertClasHmpgPage`

**REQ-1050** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCvHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCvHmpgInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvHmpgInfo`

**REQ-1051** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCvHmpgManage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCvHmpgManage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvHmpgManage`

**REQ-1052** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCvClasAjaxList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCvClasAjaxList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvClasAjaxList`

**REQ-1053** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCvTmplatView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectCvTmplatView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `selectCvTmplatView`

**REQ-1054** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertCvClasHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertCvClasHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/cv/web/CvChViewController.java` - method `insertCvClasHmpgInfo`

**REQ-1055** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL DvDietViewController 타입을 정의하여 DvDietViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - struct `DvDietViewController`

**REQ-1056** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietCalendarView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDietCalendarView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDietCalendarView`

**REQ-1057** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectDvList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDvList`

**REQ-1058** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietDetailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectDietDetailView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/dv/web/DvDietViewController.java` - method `selectDietDetailView`

**REQ-1059** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL IvIndvdlViewController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - struct `IvIndvdlViewController`

**REQ-1060** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectIndvdlView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectIndvdlView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectIndvdlView`

**REQ-1061** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectCpyrhtView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectCpyrhtView`

**REQ-1062** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectCpyrhtSubView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectCpyrhtSubView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectCpyrhtSubView`

**REQ-1063** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadCpyrhtDocFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadCpyrhtDocFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `downloadCpyrhtDocFile`

**REQ-1064** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadCpyrhtLawFile`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 downloadCpyrhtLawFile 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `downloadCpyrhtLawFile`

**REQ-1065** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectEmailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectEmailView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/iv/IvIndvdlViewController.java` - method `selectEmailView`

**REQ-1066** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL loLoginController 타입을 정의하여 loLoginController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - struct `loLoginController`

**REQ-1067** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `loginPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 loginPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `loginPage`

**REQ-1068** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `login`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 login 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `login`

**REQ-1069** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `logout`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 logout 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `logout`

**REQ-1070** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `searchIdPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchIdPage`

**REQ-1071** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `searchId`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchId`

**REQ-1072** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordAlert`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordAlert`

**REQ-1073** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordPage`

**REQ-1074** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `searchPwPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchPwPage`

**REQ-1075** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `searchPwResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 검색을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `searchPwResult`

**REQ-1076** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordAfter`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordAfter`

**REQ-1077** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updatePasswordInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `updatePasswordInfo`

**REQ-1078** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `certiPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiPage`

**REQ-1079** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `certiResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiResult 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiResult`

**REQ-1080** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `certiSucc`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 certiSucc 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `certiSucc`

**REQ-1081** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `demoLogin`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 demoLogin 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `demoLogin`

**REQ-1082** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMberAcces`메서드  (입력: mberInfo: Map<String, Object>, connectTy: String, sysId: String, request: HttpServletRequest)를 통해 insertMberAcces 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `insertMberAcces`

**REQ-1083** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `iframeTest`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 iframeTest 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/lo/web/loLoginController.java` - method `iframeTest`

**REQ-1084** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL MAMainController 타입을 정의하여 MAMainController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - struct `MAMainController`

**REQ-1085** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nfuAction`메서드  (입력: request: HttpServletRequest, model: ModelMap)를 통해 nfuAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `nfuAction`

**REQ-1086** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `indexAction`메서드  (입력: request: HttpServletRequest, model: ModelMap)를 통해 indexAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `indexAction`

**REQ-1087** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `mainAction`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, sysId, model: ModelMap)를 통해 mainAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `mainAction`

**REQ-1088** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `subAction`메서드  (입력: request: HttpServletRequest, map: CommonMap, sysId, model: ModelMap)를 통해 subAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `subAction`

**REQ-1089** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: bbsId: String, bbsTy: String, rowCo: String)를 통해 selectNttList 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `selectNttList`

**REQ-1090** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectDietList`메서드  (입력: sysId: String)를 통해 selectDietList 작업을 수행해야 한다 -> List<Map<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/ma/web/MAMainController.java` - method `selectDietList`

**REQ-1091** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL NANttController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - struct `NANttController`

**REQ-1092** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectNttList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttList`

**REQ-1093** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 insertNttPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttPage`

**REQ-1094** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectNttInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttInfo`

**REQ-1095** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttCnInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectNttCnInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttCnInfo`

**REQ-1096** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectConfmAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectConfmAt 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectConfmAt`

**REQ-1097** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 insertNttInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttInfo`

**REQ-1098** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttPage`

**REQ-1099** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttInfo`

**REQ-1100** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttConfmAt`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttConfmAt`

**REQ-1101** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttInfo`

**REQ-1102** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttFile`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttFile`

**REQ-1103** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPhtoView`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID)를 통해 selectPhtoView 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectPhtoView`

**REQ-1104** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nttFileUpload`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, model: ModelMap)를 통해 nttFileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `nttFileUpload`

**REQ-1105** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: paramMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 fileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `fileDownload`

**REQ-1106** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap, redirectAttributes: RedirectAttributes)를 통해 insertNttAnswer 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `insertNttAnswer`

**REQ-1107** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttAnswer`

**REQ-1108** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteNttAnswer`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `deleteNttAnswer`

**REQ-1109** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateBbsId`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateBbsId`

**REQ-1110** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectNttFileList`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectNttFileList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectNttFileList`

**REQ-1111** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `confmBbsChk`메서드  (입력: userInfo: Map<String, Object>, sysID: String, confmUseAt: String, bbsAuth: Map<String, Object>, paramMap: Map<String, Object>)를 통해 confmBbsChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `confmBbsChk`

**REQ-1112** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `iPinPageChk`메서드  (입력: bbsInfo: Map<String, Object>, model: ModelMap)를 통해 iPinPageChk 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `iPinPageChk`

**REQ-1113** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownChk`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, sysID, model: ModelMap)를 통해 fileDownChk 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `fileDownChk`

**REQ-1114** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateNttSttus`메서드  (입력: response: HttpServletResponse, commonMap: CommonMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `updateNttSttus`

**REQ-1115** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectRssFeed`메서드  (입력: response: HttpServletResponse, request: HttpServletRequest, paramMap: CommonMap, sysID, model: ModelMap)를 통해 selectRssFeed 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/na/web/NANttController.java` - method `selectRssFeed`

**REQ-1116** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL QrQrspnsController 타입을 정의하여 QrQrspnsController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - struct `QrQrspnsController`

**REQ-1117** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectQrspnsList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsList`

**REQ-1118** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsPage`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectQrspnsPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsPage`

**REQ-1119** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQrspnsInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 insertQrspnsInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `insertQrspnsInfo`

**REQ-1120** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectQrspnsResult`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonmap: CommonMap, model: ModelMap)를 통해 selectQrspnsResult 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `selectQrspnsResult`

**REQ-1121** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `downloadResult`메서드  (입력: sysID, response: HttpServletResponse, request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 downloadResult 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/qr/QrQrspnsController.java` - method `downloadResult`

**REQ-1122** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL sbSbscrbController 타입을 정의하여 sbSbscrbController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - struct `sbSbscrbController`

**REQ-1123** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo01`메서드  (입력: sysID, model: ModelMap)를 통해 insertSbscrbInfo01 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo01`

**REQ-1124** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo02`메서드  (입력: sysID, model: ModelMap)를 통해 insertSbscrbInfo02 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo02`

**REQ-1125** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo03`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSbscrbInfo03 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo03`

**REQ-1126** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMberIdInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMberIdInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectMberIdInfo`

**REQ-1127** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMbClasHmpgInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectMbClasHmpgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectMbClasHmpgInfo`

**REQ-1128** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo04`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSbscrbInfo04 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo04`

**REQ-1129** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSbscrbInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbInfo`

**REQ-1130** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSbscrbInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSbscrbInfo`

**REQ-1131** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSbscrbInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `updateSbscrbInfo`

**REQ-1132** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `updateChldrnInfo`

**REQ-1133** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteMberSysInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `deleteMberSysInfo`

**REQ-1134** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `deleteChldrnInfo`

**REQ-1135** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertChldrnInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertChldrnInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertChldrnInfo`

**REQ-1136** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `secsnMberInfo`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 secsnMberInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `secsnMberInfo`

**REQ-1137** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSbscrbInstt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSbscrbInstt 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSbscrbInstt`

**REQ-1138** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `indvdlinfoAgerPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 indvdlinfoAgerPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `indvdlinfoAgerPage`

**REQ-1139** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertAgreAt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertAgreAt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertAgreAt`

**REQ-1140** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMberTyPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 insertMberTyPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertMberTyPage`

**REQ-1141** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertMberTy`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertMberTy 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertMberTy`

**REQ-1142** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectClsfList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectClsfList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectClsfList`

**REQ-1143** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSysClasList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectSysClasList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `selectSysClasList`

**REQ-1144** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbPinPage`메서드  (입력: sysID, model: ModelMap, paramap: CommonMap)를 통해 insertSbscrbPinPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbPinPage`

**REQ-1145** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSbscrbPin`메서드  (입력: sysID, model: ModelMap, response: HttpServletResponse, paramMap: CommonMap, request: HttpServletRequest)를 통해 insertSbscrbPin 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sb/web/sbSbscrbController.java` - method `insertSbscrbPin`

**REQ-1146** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SiSubImgLogoController 타입을 정의하고, 필수 필드 [commonService, commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - struct `SiSubImgLogoController`

**REQ-1147** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSubImgInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectSubImgInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `selectSubImgInfo`

**REQ-1148** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSubImgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSubImgPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSubImgPage`

**REQ-1149** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSubImgInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSubImgInfo`

**REQ-1150** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSubImgPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateSubImgPage`

**REQ-1151** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateSubImgInfo`

**REQ-1152** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSubImgInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSubImgInfo`

**REQ-1153** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSubImgFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSubImgFile`

**REQ-1154** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectLogoInfo`메서드  (입력: request: HttpServletRequest, model: ModelMap, commonMap: CommonMap)를 통해 selectLogoInfo 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `selectLogoInfo`

**REQ-1155** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertSchulSongPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertSchulSongPage 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertSchulSongPage`

**REQ-1156** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertLogoInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 insertLogoInfo 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `insertLogoInfo`

**REQ-1157** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateLogoPage`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateLogoPage`

**REQ-1158** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateLogoInfo`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 갱신해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `updateLogoInfo`

**REQ-1159** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteSchulSong`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteSchulSong`

**REQ-1160** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteLogoFile`메서드  (입력: str: String)를 통해 항목을 삭제해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `deleteLogoFile`

**REQ-1161** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `applyHmpg`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, model: ModelMap, paramMap: CommonMap)를 통해 applyHmpg 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/si/web/SiSubImgLogoController.java` - method `applyHmpg`

**REQ-1162** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SPSitemapController 타입을 정의하여 SPSitemapController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - struct `SPSitemapController`

**REQ-1163** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `sitemapAction`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, sysId, model: ModelMap)를 통해 sitemapAction 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `sitemapAction`

**REQ-1164** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createMenuUrl`메서드  (입력: menuInfo: Map, menuList: List)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `createMenuUrl`

**REQ-1165** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `findCnncMenuInfo`메서드  (입력: menuList: List, menuId: Object)를 통해 항목을 검색해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sp/web/SPSitemapController.java` - method `findCnncMenuInfo`

**REQ-1166** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SvSchedulViewController 타입을 정의하여 SvSchedulViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - struct `SvSchedulViewController`

**REQ-1167** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `schdulCalendarView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulCalendarView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `schdulCalendarView`

**REQ-1168** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectSvList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectSvList`

**REQ-1169** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectWidgSvList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectWidgSvList`

**REQ-1170** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `schdulDetailView`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 schdulDetailView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `schdulDetailView`

**REQ-1171** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectSimpleSvList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 selectSimpleSvList 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/sv/web/SvSchedulViewController.java` - method `selectSimpleSvList`

**REQ-1172** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL VvVoteViewController 타입을 정의하여 VvVoteViewController 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - struct `VvVoteViewController`

**REQ-1173** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteViewList`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVoteViewList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `selectVoteViewList`

**REQ-1174** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `viewVote`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 viewVote 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `viewVote`

**REQ-1175** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `voteCompt`메서드  (입력: sysID, request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 voteCompt 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `voteCompt`

**REQ-1176** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectVoteListPagingCount2`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap, model: ModelMap)를 통해 selectVoteListPagingCount2 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/vv/web/VvVoteViewController.java` - method `selectVoteListPagingCount2`

**REQ-1177** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL WhWidgHistController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - struct `WhWidgHistController`

**REQ-1178** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgHistList`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectWidgHistList 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `selectWidgHistList`

**REQ-1179** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectWidgBakView`메서드  (입력: model: Model, commonMap: CommonMap, request: HttpServletRequest, response: HttpServletResponse)를 통해 selectWidgBakView 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `selectWidgBakView`

**REQ-1180** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `changeBakWidgHist`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, paramMap: CommonMap, model: ModelMap)를 통해 changeBakWidgHist 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/co/wh/WhWidgHistController.java` - method `changeBakWidgHist`

**REQ-1181** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AuthenticInterceptor 타입을 정의하고, 필수 필드 [commonService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/AuthenticInterceptor.java` - struct `AuthenticInterceptor`

**REQ-1182** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `preHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object)를 통해 preHandle 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/AuthenticInterceptor.java` - method `preHandle`

**REQ-1183** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SystemBaseInterceptor 타입을 정의하여 SystemBaseInterceptor 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - struct `SystemBaseInterceptor`

**REQ-1184** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `postHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object, modelAndView: ModelAndView)를 통해 postHandle 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - method `postHandle`

**REQ-1185** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `preHandle`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, handler: Object)를 통해 preHandle 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - method `preHandle`

**REQ-1186** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getConverterURI`메서드  (입력: reqUri: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/interceptor/SystemBaseInterceptor.java` - method `getConverterURI`

**REQ-1187** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonDAO 타입을 정의하여 CommonDAO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - struct `CommonDAO`

**REQ-1188** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectMap 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `selectMap`

**REQ-1189** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectObject 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `selectObject`

**REQ-1190** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `selectList`

**REQ-1191** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`메서드  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 selectPageList 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `selectPageList`

**REQ-1192** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 insertQuery 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `insertQuery`

**REQ-1193** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `updateQuery`

**REQ-1194** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonDAO.java` - method `deleteQuery`

**REQ-1195** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonFileDAO 타입을 정의하여 CommonFileDAO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java` - struct `CommonFileDAO`

**REQ-1196** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSelectMap`메서드  (입력: sqlMapId: String, parameterMap: Map)를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java` - method `getSelectMap`

**REQ-1197** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getInsertResult`메서드  (입력: sqlMapId: String, parameterMap: Object)를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java` - method `getInsertResult`

**REQ-1198** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSelectResult`메서드  (입력: sqlMapId: String, parameterMap: Map)를 통해 값을 조회해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileDAO.java` - method `getSelectResult`

**REQ-1199** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`함수  (입력: sqlId: String, paramMap: Map)를 통해 selectFileList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `selectFileList`

**REQ-1200** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`함수  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 fileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileUpload`

**REQ-1201** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`함수  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileDelete`

**REQ-1202** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`함수  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 fileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `fileDownload`

**REQ-1203** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`함수  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 excelFileDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - function `excelFileDown`

**REQ-1204** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonFileService 타입을 정의하여 CommonFileService 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - struct `CommonFileService`

**REQ-1205** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectFileList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `selectFileList`

**REQ-1206** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 fileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileUpload`

**REQ-1207** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileDelete`

**REQ-1208** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 fileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `fileDownload`

**REQ-1209** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`메서드  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 excelFileDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileService.java` - method `excelFileDown`

**REQ-1210** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonFileServiceImpl 타입을 정의하여 CommonFileServiceImpl 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - struct `CommonFileServiceImpl`

**REQ-1211** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectFileList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectFileList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `selectFileList`

**REQ-1212** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, files: List<MultipartFile>, commandMap: Map)를 통해 fileUpload 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileUpload`

**REQ-1213** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: filePath: String)를 통해 fileDelete 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileDelete`

**REQ-1214** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: commandMap: Map, request: HttpServletRequest, response: HttpServletResponse)를 통해 fileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `fileDownload`

**REQ-1215** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getBrowser`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `getBrowser`

**REQ-1216** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `excelFileDown`메서드  (입력: fileExcelPath: String, fileName: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 excelFileDown 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonFileServiceImpl.java` - method `excelFileDown`

**REQ-1217** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`함수  (입력: sqlId: String, paramMap: Map)를 통해 selectMap 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectMap`

**REQ-1218** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`함수  (입력: sqlId: String, paramMap: Map)를 통해 selectObject 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectObject`

**REQ-1219** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectList`함수  (입력: sqlId: String, paramMap: Map)를 통해 selectList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectList`

**REQ-1220** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`함수  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 selectPageList 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `selectPageList`

**REQ-1221** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 insertQuery 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `insertQuery`

**REQ-1222** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `updateQuery`

**REQ-1223** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`함수  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - function `deleteQuery`

**REQ-1224** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonService 타입을 정의하여 CommonService 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - struct `CommonService`

**REQ-1225** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectMap 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectMap`

**REQ-1226** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectObject 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectObject`

**REQ-1227** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectList`

**REQ-1228** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`메서드  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 selectPageList 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `selectPageList`

**REQ-1229** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 insertQuery 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `insertQuery`

**REQ-1230** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `updateQuery`

**REQ-1231** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonService.java` - method `deleteQuery`

**REQ-1232** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonServiceImpl 타입을 정의하여 CommonServiceImpl 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - struct `CommonServiceImpl`

**REQ-1233** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectMap`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectMap 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectMap`

**REQ-1234** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectObject`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectObject 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectObject`

**REQ-1235** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectList`메서드  (입력: sqlId: String, paramMap: Map)를 통해 selectList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectList`

**REQ-1236** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `selectPageList`메서드  (입력: sqlId: String, paramMap: Map, listCo: int, request: HttpServletRequest)를 통해 selectPageList 작업을 수행해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `selectPageList`

**REQ-1237** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `insertQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 insertQuery 작업을 수행해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `insertQuery`

**REQ-1238** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `updateQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 갱신해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `updateQuery`

**REQ-1239** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `deleteQuery`메서드  (입력: sqlId: String, paramMap: Map)를 통해 항목을 삭제해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/service/CommonServiceImpl.java` - method `deleteQuery`

**REQ-1240** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL loLoginVO 타입을 정의하여 loLoginVO 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - struct `loLoginVO`

**REQ-1241** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRetUserInfo`메서드 를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getRetUserInfo`

**REQ-1242** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setRetUserInfo`메서드  (입력: userInfo: Map)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setRetUserInfo`

**REQ-1243** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMberId`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getMberId`

**REQ-1244** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setMberId`메서드  (입력: mberId: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setMberId`

**REQ-1245** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMberNm`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getMberNm`

**REQ-1246** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setMberNm`메서드  (입력: mberNm: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setMberNm`

**REQ-1247** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMberTy`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getMberTy`

**REQ-1248** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setMberTy`메서드  (입력: mberTy: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setMberTy`

**REQ-1249** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getAdmTy`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getAdmTy`

**REQ-1250** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setAdmTy`메서드  (입력: admTy: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setAdmTy`

**REQ-1251** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getConectDate`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getConectDate`

**REQ-1252** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setConectDate`메서드  (입력: conectDate: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setConectDate`

**REQ-1253** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getConnectIp`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `getConnectIp`

**REQ-1254** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setConnectIp`메서드  (입력: connectIp: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/vo/loLoginVO.java` - method `setConnectIp`

**REQ-1255** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonFileController 타입을 정의하고, 필수 필드 [commonFileService]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - struct `CommonFileController`

**REQ-1256** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileUpload`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 fileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileUpload`

**REQ-1257** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `coFileUpload`메서드  (입력: request: HttpServletRequest, commonMap: CommonMap, model: ModelMap)를 통해 coFileUpload 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `coFileUpload`

**REQ-1258** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDelete`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commonMap: CommonMap)를 통해 fileDelete 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileDelete`

**REQ-1259** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `fileDownload`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse, commandMap: CommonMap, model: ModelMap)를 통해 fileDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/com/web/CommonFileController.java` - method `fileDownload`

**REQ-1260** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL AddonCompressionUtil 타입을 정의하여 AddonCompressionUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - struct `AddonCompressionUtil`

**REQ-1261** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: zippedFile: File)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1262** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: zippedFile: File, encoding: String)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1263** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: zippedFile: File, destDir: File)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1264** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: zippedFile: File, destDir: File, encoding: String)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1265** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: is: InputStream, destDir: File)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1266** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `unzip`메서드  (입력: is: InputStream, destDir: File, encoding: String)를 통해 unzip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `unzip`

**REQ-1267** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1268** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File, includeSrc: boolean)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1269** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File, charSetName: String, includeSrc: boolean)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1270** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File, os: OutputStream)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1271** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File, destDir: File, charSetName: String, includeSrc: boolean)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1272** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: filesToZip: File [], os: OutputStream, encoding: String)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1273** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: File, os: OutputStream, charsetName: String, includeSrc: boolean)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1274** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `zip`메서드  (입력: src: List<File>, os: OutputStream)를 통해 zip 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/AddonCompressionUtil.java` - method `zip`

**REQ-1275** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonAuth 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - struct `CommonAuth`

**REQ-1276** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuth`메서드  (입력: userInfo: Map, authorSeq: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuth`

**REQ-1277** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuth`메서드  (입력: userInfo: Map, sysId: String, authorCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuth`

**REQ-1278** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthCode`메서드  (입력: userInfo: Map, authorCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthCode`

**REQ-1279** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasMber`메서드  (입력: userInfo: Map, insttCode: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMber`

**REQ-1280** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasMber`메서드  (입력: userInfo: Map, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMber`

**REQ-1281** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForBbs`메서드  (입력: userInfo: Map, splitAuth: String, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForBbs`

**REQ-1282** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForChBbs`메서드  (입력: userInfo: Map, splitAuth: String, sysInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForChBbs`

**REQ-1283** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAuthForCrud`메서드  (입력: userInfo: Map, sysId: String, manageList: List)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAuthForCrud`

**REQ-1284** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasMasterAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMasterAuth`

**REQ-1285** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasSuperAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasSuperAuth`

**REQ-1286** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAdminAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAdminAuth`

**REQ-1287** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasCombineAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasCombineAuth`

**REQ-1288** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasAppleAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasAppleAuth`

**REQ-1289** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeSuperAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeSuperAuth`

**REQ-1290** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeAdminAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeAdminAuth`

**REQ-1291** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasManageBbsAuth`메서드  (입력: userInfo: Map, bbsAuth: Map, sysInfo: Map, bbsPrpos: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasManageBbsAuth`

**REQ-1292** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasBbsAuth`메서드  (입력: userInfo: Map, bbsAuth: Map, sysInfo: Map, type: String, bbsPrpos: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasBbsAuth`

**REQ-1293** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasReqstAdminAuth`메서드  (입력: userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasReqstAdminAuth`

**REQ-1294** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasMenuAccessAuth`메서드  (입력: userInfo: Map<String, Object>, menuAuthGroupList: List<Map<String, Object>>)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMenuAccessAuth`

**REQ-1295** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasMenuAccessAuth`메서드  (입력: userInfo: Map<String, Object>, menuAuthGroup: Map<String, Object>)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasMenuAccessAuth`

**REQ-1296** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `chkMenuAuth`메서드  (입력: menuInfo: Map)를 통해 chkMenuAuth 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `chkMenuAuth`

**REQ-1297** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasQnRegAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasQnRegAuth`

**REQ-1298** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasQnAdminAuth`메서드  (입력: userInfo: Map)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasQnAdminAuth`

**REQ-1299** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `hasHomeCMSAccessAuth`메서드  (입력: request: HttpServletRequest, userInfo: Map, sysId: String)를 통해 존재 여부를 확인해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonAuth.java` - method `hasHomeCMSAccessAuth`

**REQ-1300** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonBuilderClass 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - struct `CommonBuilderClass`

**REQ-1301** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createAppleHeader`메서드  (입력: sysId: String, menuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createAppleHeader`

**REQ-1302** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeader`메서드  (입력: sysId: String, menuList: List, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeader`

**REQ-1303** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebLeft`메서드  (입력: sysId: String, menuList: List, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLeft`

**REQ-1304** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeaderTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeaderTmplat`

**REQ-1305** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebHeaderTmplat_3rdLev`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebHeaderTmplat_3rdLev`

**REQ-1306** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createMobileHeaderTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createMobileHeaderTmplat`

**REQ-1307** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebLeftTmplat`메서드  (입력: sysId: String, menuList: List, tmplatMenuId: String, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLeftTmplat`

**REQ-1308** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebTab`메서드  (입력: sysId: String, tabList: List, cnncMenuList: List, menuList: List, tmplatMenuId: String)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebTab`

**REQ-1309** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `findCnncMenuInfo`메서드  (입력: cnncMenuList: List, cncMenuId: Object)를 통해 항목을 검색해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `findCnncMenuInfo`

**REQ-1310** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createMenuUrl`메서드  (입력: menuInfo: Map, cnncMenuList: List)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createMenuUrl`

**REQ-1311** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createSubImg`메서드  (입력: sysId: String, subImgPath: String, subImgNm: String)를 통해 새 리소스를 생성해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createSubImg`

**REQ-1312** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createWebLogo`메서드  (입력: sysId: String, sysNm: String, logoPath: String, logoNm: String)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonBuilderClass.java` - method `createWebLogo`

**REQ-1313** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonGlobals 타입을 정의하고, 필수 필드 [GLOBALS_FILE]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java` - struct `CommonGlobals`

**REQ-1314** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getConfig`메서드 를 통해 값을 조회해야 한다 -> Properties

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java` - method `getConfig`

**REQ-1315** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getProperty`메서드  (입력: key: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java` - method `getProperty`

**REQ-1316** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `set`메서드  (입력: key: String, value: String)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonGlobals.java` - method `set`

**REQ-1317** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonHoliday 타입을 정의하여 CommonHoliday 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - struct `CommonHoliday`

**REQ-1318** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getLunarDate`메서드  (입력: date: long)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `getLunarDate`

**REQ-1319** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSolarDate`메서드  (입력: date: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `getSolarDate`

**REQ-1320** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isLegalHoliday`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `isLegalHoliday`

**REQ-1321** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isWeekend`메서드  (입력: date: long)를 통해 isWeekend 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `isWeekend`

**REQ-1322** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isAlternative`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonHoliday.java` - method `isAlternative`

**REQ-1323** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonLog 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonLog.java` - struct `CommonLog`

**REQ-1324** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `debug`메서드  (입력: e: Exception, c, methodNm: String)를 통해 debug 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonLog.java` - method `debug`

**REQ-1325** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonMap 타입을 정의하여 CommonMap 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - struct `CommonMap`

**REQ-1326** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `get`메서드  (입력: key: String)를 통해 값을 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `get`

**REQ-1327** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getArrToStr`메서드  (입력: key: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `getArrToStr`

**REQ-1328** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `put`메서드  (입력: key: String, value: Object)를 통해 put 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `put`

**REQ-1329** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `remove`메서드  (입력: key: String)를 통해 항목을 제거해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `remove`

**REQ-1330** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `containsKey`메서드  (입력: key: String)를 통해 containsKey 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `containsKey`

**REQ-1331** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `containsValue`메서드  (입력: value: Object)를 통해 containsValue 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `containsValue`

**REQ-1332** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `clear`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `clear`

**REQ-1333** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `entrySet`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> Set<Entry<String, Object>>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `entrySet`

**REQ-1334** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `keySet`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> Set<String>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `keySet`

**REQ-1335** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `isEmpty`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `isEmpty`

**REQ-1336** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `putAll`메서드  (입력: m: Map<? extends String, ?extends Object>)를 통해 putAll 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `putAll`

**REQ-1337** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMap`메서드 를 통해 값을 조회해야 한다 -> Map<String,Object>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMap.java` - method `getMap`

**REQ-1338** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonMenuAccess 타입을 정의하여 CommonMenuAccess 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - struct `CommonMenuAccess`

**REQ-1339** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuAccessCheck`메서드  (입력: request: HttpServletRequest, paramMap: CommonMap, sysId: String, menuTy: String)를 통해 menuAccessCheck 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `menuAccessCheck`

**REQ-1340** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `noneMenuIdAccess`메서드  (입력: paramMap: CommonMap, userInfo: Map<String, Object>, sysInfo: Map<String, Object>)를 통해 noneMenuIdAccess 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `noneMenuIdAccess`

**REQ-1341** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `clasHmpgAccessCheck`메서드  (입력: userInfo: Map<String, Object>, chMberInfo: Map<String, Object>, sysId: String)를 통해 clasHmpgAccessCheck 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMenuAccess.java` - method `clasHmpgAccessCheck`

**REQ-1342** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonMetaClass 타입을 정의하여 CommonMetaClass 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMetaClass.java` - struct `CommonMetaClass`

**REQ-1343** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getServerMetaInfo`메서드 를 통해 값을 조회해야 한다 -> Map<String,String>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonMetaClass.java` - method `getServerMetaInfo`

**REQ-1344** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonPaging 타입을 정의하여 CommonPaging 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - struct `CommonPaging`

**REQ-1345** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `CommonPaging`메서드  (입력: request: HttpServletRequest, totalCo: int, pageSn: int, listCo: int, paramMap: Map)를 통해 CommonPaging 작업을 수행해야 한다 -> {
		// 현재페이지
		currPage = pageSn;
		// 첫페이지
		firstPage = 1;
		// 마지막페이지
		totalPage = totalCo/listCo;
		int addList = totalCo%listCo;
		if(addList > 0)
			totalPage += 1;
		lastPage = totalPage;
		// 이전페이지
		prevPage = 0;
		if(currPage > pageDefaultCo){
			if(currPage%pageDefaultCo>0){
				prevPage = currPage/pageDefaultCo*pageDefaultCo;
			} else {
				prevPage = (currPage/pageDefaultCo-1)*pageDefaultCo;
			}
		}
		// 다음페이지
		nextPage = 0;
		if(lastPage > pageDefaultCo){
			if(currPage%pageDefaultCo>0){
				nextPage = (currPage/pageDefaultCo+1)*pageDefaultCo+1;
			} else {
				nextPage = (currPage/pageDefaultCo)*pageDefaultCo+1;
			}
			if(nextPage > lastPage){
				nextPage = 0;
			}
		}
		// 페이징 그리기
		pageTag = createPageTag(request, totalCo, listCo, paramMap);
	}

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `CommonPaging`

**REQ-1346** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `createPageTag`메서드  (입력: request: HttpServletRequest, totalCo: int, listCo: int, paramMap: Map)를 통해 새 리소스를 생성해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `createPageTag`

**REQ-1347** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getFirstPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getFirstPage`

**REQ-1348** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setFirstPage`메서드  (입력: firstPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setFirstPage`

**REQ-1349** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getLastPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getLastPage`

**REQ-1350** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setLastPage`메서드  (입력: lastPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setLastPage`

**REQ-1351** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCurrPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getCurrPage`

**REQ-1352** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setCurrPage`메서드  (입력: currPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setCurrPage`

**REQ-1353** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPrevPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getPrevPage`

**REQ-1354** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setPrevPage`메서드  (입력: prevPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setPrevPage`

**REQ-1355** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getNextPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getNextPage`

**REQ-1356** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setNextPage`메서드  (입력: nextPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setNextPage`

**REQ-1357** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPageTag`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getPageTag`

**REQ-1358** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTotalPage`메서드 를 통해 값을 조회해야 한다 -> int

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `getTotalPage`

**REQ-1359** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setTotalPage`메서드  (입력: totalPage: int)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonPaging.java` - method `setTotalPage`

**REQ-1360** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CommonUtil 타입을 정의하고, 필수 필드 [log, returnPath]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - struct `CommonUtil`

**REQ-1361** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMainLayoutPathBySysID`메서드  (입력: sysID: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getMainLayoutPathBySysID`

**REQ-1362** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSubLayoutPathBySysID`메서드  (입력: sysID: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getSubLayoutPathBySysID`

**REQ-1363** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSalt`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getSalt`

**REQ-1364** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPublicIpByUser`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getPublicIpByUser`

**REQ-1365** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `alertException`메서드  (입력: response: HttpServletResponse, message: String)를 통해 alertException 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `alertException`

**REQ-1366** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `alertException`메서드  (입력: response: HttpServletResponse, message: String, url: String)를 통해 alertException 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `alertException`

**REQ-1367** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getParamMapInfo`메서드  (입력: commonMap: CommonMap)를 통해 값을 조회해야 한다 -> CommonMap

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getParamMapInfo`

**REQ-1368** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `GetEleFromString`메서드  (입력: _strData: String, _strSplit: String)를 통해 값을 조회해야 한다 -> Vector

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `GetEleFromString`

**REQ-1369** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getCommaString`메서드  (입력: str: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getCommaString`

**REQ-1370** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDelTag`메서드  (입력: reqValue: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getDelTag`

**REQ-1371** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPdYear`메서드 를 통해 값을 조회해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getPdYear`

**REQ-1372** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPreYear`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getPreYear`

**REQ-1373** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getYear`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getYear`

**REQ-1374** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMonth`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getMonth`

**REQ-1375** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getAddMonth`메서드  (입력: paraDate: String, addCnt: int)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getAddMonth`

**REQ-1376** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDate`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getDate`

**REQ-1377** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDateTime`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getDateTime`

**REQ-1378** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getDate24Time2`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getDate24Time2`

**REQ-1379** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getYestesrDate`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getYestesrDate`

**REQ-1380** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTomorrowDate`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getTomorrowDate`

**REQ-1381** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMonthFirst`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getMonthFirst`

**REQ-1382** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMonthEnmt`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getMonthEnmt`

**REQ-1383** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getBrwsr`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getBrwsr`

**REQ-1384** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getBrwsrVer`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getBrwsrVer`

**REQ-1385** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTrmnl`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getTrmnl`

**REQ-1386** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOs`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getOs`

**REQ-1387** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getOsVer`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getOsVer`

**REQ-1388** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRefer`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getRefer`

**REQ-1389** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptAes`메서드  (입력: message: String)를 통해 encryptAes 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `encryptAes`

**REQ-1390** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `decryptAes`메서드  (입력: encrypted: String)를 통해 decryptAes 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `decryptAes`

**REQ-1391** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `hexToByteArray`메서드  (입력: hex: String)를 통해 hexToByteArray 작업을 수행해야 한다 -> byte[]

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `hexToByteArray`

**REQ-1392** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `byteArrayToHex`메서드  (입력: ba: byte[])를 통해 byteArrayToHex 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `byteArrayToHex`

**REQ-1393** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `encryptSha`메서드  (입력: data: String)를 통해 encryptSha 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `encryptSha`

**REQ-1394** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nvl`메서드  (입력: data: String)를 통해 nvl 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `nvl`

**REQ-1395** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `nvl`메서드  (입력: data: Object)를 통해 nvl 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `nvl`

**REQ-1396** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getTextareaPrint`메서드  (입력: reqValue: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getTextareaPrint`

**REQ-1397** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `writeFileText`메서드  (입력: filePath: String, fileNm: String, msg: String)를 통해 데이터를 쓰기해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `writeFileText`

**REQ-1398** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getInsttCode`메서드  (입력: commonMap: CommonMap, userInfo: Map, bestInstt: Map)를 통해 값을 조회해야 한다 -> CommonMap

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getInsttCode`

**REQ-1399** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setDisposition`메서드  (입력: filename: String, request: HttpServletRequest, response: HttpServletResponse)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `setDisposition`

**REQ-1400** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `commonExcelDownload`메서드  (입력: thArray: String[], keyArray: String[], tdList: List, fileName: String, response: HttpServletResponse, request: HttpServletRequest)를 통해 commonExcelDownload 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `commonExcelDownload`

**REQ-1401** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `xlsxToList`메서드  (입력: response: HttpServletResponse, filePath: String, columArray: String[])를 통해 xlsxToList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `xlsxToList`

**REQ-1402** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `xlsToList`메서드  (입력: response: HttpServletResponse, filePath: String, columArray: String[])를 통해 xlsToList 작업을 수행해야 한다 -> List

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `xlsToList`

**REQ-1403** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getByteCalcualtion`메서드  (입력: bytes: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CommonUtil.java` - method `getByteCalcualtion`

**REQ-1404** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL CustomArgumentResolver 타입을 정의하여 CustomArgumentResolver 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - struct `CustomArgumentResolver`

**REQ-1405** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resolveArgument`메서드  (입력: arg0: MethodParameter, arg1: ModelAndViewContainer, arg2: NativeWebRequest, arg3: WebDataBinderFactory)를 통해 resolveArgument 작업을 수행해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - method `resolveArgument`

**REQ-1406** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `supportsParameter`메서드  (입력: arg0: MethodParameter)를 통해 supportsParameter 작업을 수행해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/CustomArgumentResolver.java` - method `supportsParameter`

**REQ-1407** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL GetAccesAddrsInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/GetAccesAddrsInfo.java` - struct `GetAccesAddrsInfo`

**REQ-1408** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getPvtesblIp`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/GetAccesAddrsInfo.java` - method `getPvtesblIp`

**REQ-1409** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMacAddrs`메서드 를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/GetAccesAddrsInfo.java` - method `getMacAddrs`

**REQ-1410** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SystemInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - struct `SystemInfo`

**REQ-1411** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuInitAt`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `menuInitAt`

**REQ-1412** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `menuUpdateAt`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `menuUpdateAt`

**REQ-1413** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initMenuInfo`메서드 를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `initMenuInfo`

**REQ-1414** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `addMenuInfo`메서드  (입력: menuList: List, menuId: String)를 통해 항목을 추가해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `addMenuInfo`

**REQ-1415** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMenuInfo`메서드  (입력: sysId: String, menuId: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `getMenuInfo`

**REQ-1416** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getMenuLocTitle`메서드  (입력: sysId: String, menuId: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `getMenuLocTitle`

**REQ-1417** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `domnInitAt`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> boolean

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `domnInitAt`

**REQ-1418** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `initDomnInfo`메서드  (입력: domnList: List)를 통해 초기화를 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `initDomnInfo`

**REQ-1419** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `resetSysDomn`메서드  (입력: domnList: List)를 통해 resetSysDomn 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `resetSysDomn`

**REQ-1420** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `matchSysDomn`메서드  (입력: request: HttpServletRequest)를 통해 matchSysDomn 작업을 수행해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemInfo.java` - method `matchSysDomn`

**REQ-1421** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL SystemSessionInfo 타입을 정의하고, 필수 필드 [log]를 포함해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - struct `SystemSessionInfo`

**REQ-1422** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSystemInfo`메서드  (입력: sysInfo: Map<String, Object>)를 통해 값을 설정해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `setSystemInfo`

**REQ-1423** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSystemInfo`메서드  (입력: sysId: String)를 통해 값을 조회해야 한다 -> Map<String, Object>

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSystemInfo`

**REQ-1424** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `setSessionInfo`메서드  (입력: request: HttpServletRequest, attrNm: String, attrValue: Object)를 통해 값을 설정해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `setSessionInfo`

**REQ-1425** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSessionInfo`메서드  (입력: request: HttpServletRequest, attrNm: String)를 통해 값을 조회해야 한다 -> Object

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionInfo`

**REQ-1426** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSessionSysInfo`메서드  (입력: request: HttpServletRequest, sysId: String)를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionSysInfo`

**REQ-1427** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSessionUserInfo`메서드  (입력: request: HttpServletRequest, sysId: String)를 통해 값을 조회해야 한다 -> Map

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionUserInfo`

**REQ-1428** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSessionId`메서드  (입력: request: HttpServletRequest)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/SystemSessionInfo.java` - method `getSessionId`

**REQ-1429** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL WebFilterUtil 타입을 정의하여 WebFilterUtil 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - struct `WebFilterUtil`

**REQ-1430** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSecCheckReturnStr`메서드  (입력: inStr: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - method `getSecCheckReturnStr`

**REQ-1431** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSecTxt`메서드  (입력: str: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - method `getSecTxt`

**REQ-1432** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getSecReverseTxt`메서드  (입력: str: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - method `getSecReverseTxt`

**REQ-1433** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `getRemoveTag`메서드  (입력: str: String)를 통해 값을 조회해야 한다 -> String

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/utl/WebFilterUtil.java` - method `getRemoveTag`

**REQ-1434** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL poiComboSample 타입을 정의하여 poiComboSample 데이터 구조해야 한다

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/poiComboSample.java` - struct `poiComboSample`

**REQ-1435** [MUST] _(confidence: 60%)_

THE SYSTEM SHALL `sampleMethod`메서드  (입력: request: HttpServletRequest, response: HttpServletResponse)를 통해 sampleMethod 작업을 수행해야 한다 -> void

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.klic.nForU_v3.3/src/main/java/egovframework/poiComboSample.java` - method `sampleMethod`

## Summary

| Metric | Value |
|--------|-------|
| Total Requirements | 1435 |
| High Confidence | 0 |
| Medium Confidence | 1435 |
| Low Confidence | 0 |
| Overall Confidence | 63.8% |
