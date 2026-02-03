# Phase 3: 부가 기능 시스템 - 설계 문서

---
spec_id: "edu-homepage-platform/phase-3-addon"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"
phase: "design"
---

## 1. 아키텍처 설계

### 1.1 시스템 아키텍처

```
┌─────────────────────────────────────────────────────────────────┐
│                         Frontend (React 19)                      │
├─────────────────────────────────────────────────────────────────┤
│  Popup Management  │  Banner Management  │  Widget Management   │
│  ┌──────────────┐  │  ┌──────────────┐   │  ┌──────────────┐   │
│  │ PopupList    │  │  │ BannerList   │   │  │ WidgetList   │   │
│  │ PopupForm    │  │  │ BannerForm   │   │  │ LayoutEditor │   │
│  └──────────────┘  │  └──────────────┘   │  └──────────────┘   │
│                                                                  │
│  Statistics Dashboard                                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐        │
│  │ VisitorChart │  │ PostChart    │  │ DeviceChart  │        │
│  └──────────────┘  └──────────────┘  └──────────────┘        │
├─────────────────────────────────────────────────────────────────┤
│                      API Gateway (Spring MVC)                   │
├─────────────────────────────────────────────────────────────────┤
│  PopupService  │  BannerService  │  WidgetService  │  StatsService │
├─────────────────────────────────────────────────────────────────┤
│                      Service Layer                              │
├─────────────────────────────────────────────────────────────────┤
│  PopupMapper  │  BannerMapper  │  WidgetMapper  │  StatsMapper   │
├─────────────────────────────────────────────────────────────────┤
│                      Data Access Layer                          │
├─────────────────────────────────────────────────────────────────┤
│  PostgreSQL / Tibero                                            │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 모듈 구성

| 모듈 | 패키지 | 책임 |
|------|--------|------|
| PopupService | egovframework.edu.popup.service | 팝업 CRUD, 노출 제어 |
| BannerService | egovframework.edu.banner.service | 배너 CRUD, 슬라이드 |
| WidgetService | egovframework.edu.widget.service | 위젯 CRUD, 레이아웃 |
| StatisticsService | egovframework.edu.statistics.service | 통계 집계, 조회 |

---

## 2. 클래스 설계

### 2.1 팝업 모듈

#### PopupService

```java
package egovframework.edu.popup.service;

@Service
@RequiredArgsConstructor
@Transactional
public class PopupService {
    private final PopupMapper popupMapper;
    private final CookieService cookieService;

    /**
     * 팝업 목록 조회
     */
    public List<PopupVO> selectPopupList(PopupVO popupVO) {
        return popupMapper.selectPopupList(popupVO);
    }

    /**
     * 노출 중인 팝업 목록 조회
     * - 현재 시간이 STRT_DT ~ END_DT 사이
     * - USE_AT = 'Y'
     */
    public List<PopupVO> selectActivePopup() {
        return popupMapper.selectActivePopup(LocalDateTime.now());
    }

    /**
     * 사용자별 숨긴 팝업 필터링
     */
    public List<PopupVO> selectVisiblePopup(List<PopupVO> activePopups,
                                           String sessionId,
                                           String mberId) {
        List<String> hiddenPopupIds = cookieService.getHiddenPopupIds(sessionId, mberId);
        return activePopups.stream()
            .filter(p -> !hiddenPopupIds.contains(p.getPopupId()))
            .collect(Collectors.toList());
    }

    /**
     * 팝업 등록
     */
    public int insertPopup(PopupVO popupVO) {
        return popupMapper.insertPopup(popupVO);
    }

    /**
     * 팝업 수정
     */
    public int updatePopup(PopupVO popupVO) {
        return popupMapper.updatePopup(popupVO);
    }

    /**
     * 팝업 삭제
     */
    public int deletePopup(String popupId) {
        return popupMapper.deletePopup(popupId);
    }

    /**
     * "오늘 하루 보지 않기" 처리
     */
    public void hidePopup(String popupId, String sessionId, String mberId) {
        cookieService.addHiddenPopup(popupId, sessionId, mberId);
    }
}
```

#### PopupVO

```java
package egovframework.edu.popup.vo;

@Getter
@Setter
public class PopupVO {
    private String popupId;
    private String popupTtl;       // 제목
    private String popupCn;        // 내용 (HTML)
    private int popupWidth;
    private int popupHeight;
    private int leftPstn;          // 왼쪽 위치
    private int topPstn;           // 위쪽 위치
    private LocalDateTime strtDt;
    private LocalDateTime endDt;
    private int popupOrdr;
    private String useAt;
    private LocalDateTime frstRegistDt;
    private LocalDateTime lastUpdtDt;
}
```

---

### 2.2 배너 모듈

#### BannerService

```java
package egovframework.edu.banner.service;

@Service
@RequiredArgsConstructor
@Transactional
public class BannerService {
    private final BannerMapper bannerMapper;
    private final FileService fileService;

    /**
     * 배너 목록 조회
     */
    public List<BannerVO> selectBannerList(BannerVO bannerVO) {
        return bannerMapper.selectBannerList(bannerVO);
    }

    /**
     * 노출 중인 배너 목록 조회
     * - 배너 타입별
     * - 현재 시간이 STRT_DT ~ END_DT 사이
     * - USE_AT = 'Y'
     * - BANNER_ORDR 기준 정렬
     */
    public List<BannerVO> selectActiveBanner(String bannerTy) {
        return bannerMapper.selectActiveBanner(bannerTy, LocalDateTime.now());
    }

    /**
     * 배너 등록 (이미지 포함)
     */
    @Transactional
    public int insertBanner(BannerVO bannerVO, MultipartFile bannerImg) throws IOException {
        // 이미지 업로드
        if (bannerImg != null && !bannerImg.isEmpty()) {
            String fileUrl = fileService.uploadImage(bannerImg, "banner");
            bannerVO.setBannerImg(fileUrl);
        }
        return bannerMapper.insertBanner(bannerVO);
    }

    /**
     * 배너 수정
     */
    @Transactional
    public int updateBanner(BannerVO bannerVO, MultipartFile bannerImg) throws IOException {
        // 기존 배너 조회
        BannerVO existing = bannerMapper.selectBanner(bannerVO.getBannerId());

        // 새 이미지 업로드
        if (bannerImg != null && !bannerImg.isEmpty()) {
            // 기존 이미지 삭제
            if (existing.getBannerImg() != null) {
                fileService.deleteFile(existing.getBannerImg());
            }
            String fileUrl = fileService.uploadImage(bannerImg, "banner");
            bannerVO.setBannerImg(fileUrl);
        }

        return bannerMapper.updateBanner(bannerVO);
    }

    /**
     * 배너 삭제
     */
    @Transactional
    public int deleteBanner(String bannerId) {
        // 기존 배너 조회
        BannerVO existing = bannerMapper.selectBanner(bannerId);

        // 이미지 삭제
        if (existing.getBannerImg() != null) {
            fileService.deleteFile(existing.getBannerImg());
        }

        return bannerMapper.deleteBanner(bannerId);
    }

    /**
     * 배너 순서 변경
     */
    public int updateBannerOrder(List<BannerVO> bannerList) {
        int count = 0;
        for (BannerVO banner : bannerList) {
            count += bannerMapper.updateBannerOrder(banner);
        }
        return count;
    }
}
```

#### BannerVO

```java
package egovframework.edu.banner.vo;

@Getter
@Setter
public class BannerVO {
    private String bannerId;
    private String bannerNm;
    private String bannerTy;        // MAIN/SUB/FOOTER
    private String bannerImg;       // 이미지 파일 경로
    private String linkUrl;
    private String linkTy;          // _self/_blank
    private LocalDateTime strtDt;
    private LocalDateTime endDt;
    private int bannerOrdr;
    private String useAt;
    private LocalDateTime frstRegistDt;
    private LocalDateTime lastUpdtDt;
}
```

---

### 2.3 위젯 모듈

#### WidgetService

```java
package egovframework.edu.widget.service;

@Service
@RequiredArgsConstructor
@Transactional
public class WidgetService {
    private final WidgetMapper widgetMapper;
    private final NoticeWidgetService noticeWidgetService;
    private final ScheduleWidgetService scheduleWidgetService;
    private final MealWidgetService mealWidgetService;
    private final GalleryWidgetService galleryWidgetService;

    /**
     * 위젯 목록 조회
     */
    public List<WidgetVO> selectWidgetList(WidgetVO widgetVO) {
        return widgetMapper.selectWidgetList(widgetVO);
    }

    /**
     * 노출 중인 위젯 목록 조회
     */
    public List<WidgetVO> selectActiveWidget() {
        return widgetMapper.selectActiveWidget();
    }

    /**
     * 위젯 등록
     */
    public int insertWidget(WidgetVO widgetVO) {
        return widgetMapper.insertWidget(widgetVO);
    }

    /**
     * 위젯 수정
     */
    public int updateWidget(WidgetVO widgetVO) {
        return widgetMapper.updateWidget(widgetVO);
    }

    /**
     * 위젯 삭제
     */
    public int deleteWidget(String widgetId) {
        return widgetMapper.deleteWidget(widgetId);
    }

    /**
     * 위젯 데이터 조회 (위젯 타입별)
     */
    public Map<String, Object> getWidgetData(String widgetId, String widgetTyCode) {
        return switch (widgetTyCode) {
            case "NOTICE" -> noticeWidgetService.getWidgetData(widgetId);
            case "SCHEDULE" -> scheduleWidgetService.getWidgetData(widgetId);
            case "MEAL" -> mealWidgetService.getWidgetData(widgetId);
            case "GALLERY" -> galleryWidgetService.getWidgetData(widgetId);
            default -> Map.of();
        };
    }
}
```

#### NoticeWidgetService

```java
package egovframework.edu.widget.service;

@Service
@RequiredArgsConstructor
public class NoticeWidgetService {
    private final NttMapper nttMapper;

    /**
     * 공지사항 위젯 데이터 조회
     * - 최신 N개 공지사항
     */
    public Map<String, Object> getWidgetData(String widgetId) {
        // 위젯 설정 조회
        WidgetConfigVO config = getWidgetConfig(widgetId);
        String bbsId = config.getConfigValue("bbsId", "NOTICE");
        int limit = config.getConfigInt("limit", 5);

        // 공지사항 조회
        List<NttVO> notices = nttMapper.selectRecentNtt(bbsId, limit);

        return Map.of(
            "notices", notices,
            "bbsId", bbsId,
            "limit", limit
        );
    }
}
```

---

### 2.4 통계 모듈

#### StatisticsService

```java
package egovframework.edu.statistics.service;

@Service
@RequiredArgsConstructor
public class StatisticsService {
    private final VisitLogMapper visitLogMapper;
    private final StatsSummaryMapper statsSummaryMapper;

    /**
     * 방문자 통계 조회
     */
    public VisitorStatsVO getVisitorStats(LocalDate startDt, LocalDate endDt) {
        // 기간별 방문자 통계
        List<DailyVisitVO> dailyVisits = visitLogMapper.selectDailyVisitStats(startDt, endDt);

        // 집계
        long totalVisit = dailyVisits.stream().mapToLong(DailyVisitVO::getTotalVisit).sum();
        long uniqueVisit = dailyVisits.stream().mapToLong(DailyVisitVO::getUniqueVisit).sum();
        long pageView = dailyVisits.stream().mapToLong(DailyVisitVO::getPageView).sum();

        return VisitorStatsVO.builder()
            .startDt(startDt)
            .endDt(endDt)
            .totalVisit(totalVisit)
            .uniqueVisit(uniqueVisit)
            .pageView(pageView)
            .dailyVisits(dailyVisits)
            .build();
    }

    /**
     * 일별 방문자 그래프 데이터
     */
    public List<ChartPointVO> getDailyVisitorChart(LocalDate startDt, LocalDate endDt) {
        return visitLogMapper.selectDailyVisitStats(startDt, endDt).stream()
            .map(v -> new ChartPointVO(v.getVisitDt(), v.getTotalVisit()))
            .collect(Collectors.toList());
    }

    /**
     * 게시글 통계
     */
    public PostStatsVO getPostStats(LocalDate startDt, LocalDate endDt) {
        List<DailyPostVO> dailyPosts = nttMapper.selectDailyPostStats(startDt, endDt);

        return PostStatsVO.builder()
            .totalPost(dailyPosts.stream().mapToLong(DailyPostVO::getPostCnt).sum())
            .dailyPosts(dailyPosts)
            .build();
    }

    /**
     * 회원 통계
     */
    public MemberStatsVO getMemberStats(LocalDate startDt, LocalDate endDt) {
        List<DailyMemberVO> dailyMembers = mberMapper.selectDailyMemberStats(startDt, endDt);

        return MemberStatsVO.builder()
            .totalMember(dailyMembers.stream().mapToLong(DailyMemberVO::getMemberCnt).sum())
            .dailyMembers(dailyMembers)
            .build();
    }

    /**
     * 페이지 랭킹
     */
    public List<PageRankingVO> getPageRanking(LocalDate startDt, LocalDate endDt, int limit) {
        return visitLogMapper.selectPageRanking(startDt, endDt, limit);
    }

    /**
     * 접속 기기 통계
     */
    public DeviceStatsVO getDeviceStats(LocalDate startDt, LocalDate endDt) {
        List<DeviceCountVO> deviceCounts = visitLogMapper.selectDeviceStats(startDt, endDt);

        return DeviceStatsVO.builder()
            .pc(getDeviceCount(deviceCounts, "PC"))
            .mobile(getDeviceCount(deviceCounts, "MOBILE"))
            .tablet(getDeviceCount(deviceCounts, "TABLET"))
            .build();
    }

    private long getDeviceCount(List<DeviceCountVO> list, String deviceTy) {
        return list.stream()
            .filter(d -> d.getDeviceTy().equals(deviceTy))
            .mapToLong(DeviceCountVO::getCount)
            .sum();
    }
}
```

---

## 3. API 설계

### 3.1 팝업 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/popup/selectPopupList.do` | searchType, keyword | List<PopupVO> |
| GET | `/api/v1/popup/selectPopup.do` | popupId | PopupVO |
| POST | `/api/v1/popup/insertPopup.do` | PopupVO | popupId |
| PUT | `/api/v1/popup/updatePopup.do` | PopupVO | - |
| DELETE | `/api/v1/popup/deletePopup.do` | popupId | - |
| GET | `/api/v1/popup/selectActivePopup.do` | - | List<PopupVO> |
| POST | `/api/v1/popup/hidePopup.do` | popupId | - |

### 3.2 배너 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/banner/selectBannerList.do` | searchType, keyword | List<BannerVO> |
| GET | `/api/v1/banner/selectBanner.do` | bannerId | BannerVO |
| POST | `/api/v1/banner/insertBanner.do` | Multipart | bannerId |
| PUT | `/api/v1/banner/updateBanner.do` | Multipart | - |
| DELETE | `/api/v1/banner/deleteBanner.do` | bannerId | - |
| GET | `/api/v1/banner/selectActiveBanner.do` | bannerTy | List<BannerVO> |
| PUT | `/api/v1/banner/updateBannerOrder.do` | List<BannerVO> | - |

### 3.3 위젯 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/widget/selectWidgetList.do` | - | List<WidgetVO> |
| GET | `/api/v1/widget/selectWidget.do` | widgetId | WidgetVO |
| POST | `/api/v1/widget/insertWidget.do` | WidgetVO | widgetId |
| PUT | `/api/v1/widget/updateWidget.do` | WidgetVO | - |
| DELETE | `/api/v1/widget/deleteWidget.do` | widgetId | - |
| GET | `/api/v1/widget/selectActiveWidget.do` | - | List<WidgetVO> |
| GET | `/api/v1/widget/{widgetTy}/data.do` | widgetId | Map<String, Object> |

### 3.4 통계 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/statistics/selectVisitorStats.do` | startDt, endDt | VisitorStatsVO |
| GET | `/api/v1/statistics/selectDailyVisitor.do` | startDt, endDt | List<ChartPointVO> |
| GET | `/api/v1/statistics/selectPostStats.do` | startDt, endDt | PostStatsVO |
| GET | `/api/v1/statistics/selectMemberStats.do` | startDt, endDt | MemberStatsVO |
| GET | `/api/v1/statistics/selectPageRanking.do` | startDt, endDt, limit | List<PageRankingVO> |
| GET | `/api/v1/statistics/selectDeviceStats.do` | startDt, endDt | DeviceStatsVO |

---

## 4. 컴포넌트 설계

### 4.1 팝업 컴포넌트 (React)

```typescript
// frontend/src/components/common/Popup.tsx
interface PopupProps {
  popup: PopupVO;
  onClose: () => void;
  onHide: () => void;
}

export const Popup: React.FC<PopupProps> = ({ popup, onClose, onHide }) => {
  return (
    <div
      className="fixed z-50 bg-white shadow-lg border"
      style={{
        left: `${popup.leftPstn}px`,
        top: `${popup.topPstn}px`,
        width: `${popup.popupWidth}px`,
        height: `${popup.popupHeight}px`,
      }}
    >
      {/* 팝업 헤더 */}
      <div className="flex justify-between items-center p-2 border-b bg-gray-100">
        <h3 className="font-semibold">{popup.popupTtl}</h3>
        <button onClick={onClose} className="text-gray-500 hover:text-gray-700">
          ✕
        </button>
      </div>

      {/* 팝업 내용 */}
      <div
        className="p-4 overflow-auto"
        dangerouslySetInnerHTML={{ __html: popup.popupCn }}
        style={{ height: `${popup.popupHeight - 80}px` }}
      />

      {/* 오늘 하루 보지 않기 */}
      <div className="flex justify-between items-center p-2 border-t">
        <label className="flex items-center text-sm">
          <input type="checkbox" onChange={onHide} className="mr-2" />
          오늘 하루 보지 않기
        </label>
        <button onClick={onClose} className="px-3 py-1 bg-gray-200 text-sm rounded">
          닫기
        </button>
      </div>
    </div>
  );
};
```

### 4.2 배너 슬라이더 컴포넌트

```typescript
// frontend/src/components/common/BannerSlider.tsx
interface BannerSliderProps {
  banners: BannerVO[];
  autoPlay?: boolean;
  interval?: number;
}

export const BannerSlider: React.FC<BannerSliderProps> = ({
  banners,
  autoPlay = true,
  interval = 5000,
}) => {
  const [currentIndex, setCurrentIndex] = useState(0);
  const [isPaused, setIsPaused] = useState(false);

  useEffect(() => {
    if (!autoPlay || isPaused) return;

    const timer = setInterval(() => {
      setCurrentIndex((prev) => (prev + 1) % banners.length);
    }, interval);

    return () => clearInterval(timer);
  }, [autoPlay, isPaused, interval, banners.length]);

  const handleNext = () => {
    setCurrentIndex((prev) => (prev + 1) % banners.length);
  };

  const handlePrev = () => {
    setCurrentIndex((prev) => (prev - 1 + banners.length) % banners.length);
  };

  const handleBannerClick = (banner: BannerVO) => {
    if (banner.linkUrl) {
      window.open(banner.linkUrl, banner.linkTy);
    }
  };

  return (
    <div
      className="relative overflow-hidden"
      onMouseEnter={() => setIsPaused(true)}
      onMouseLeave={() => setIsPaused(false)}
    >
      {/* 배너 이미지 */}
      <div
        className="flex transition-transform duration-500"
        style={{ transform: `translateX(-${currentIndex * 100}%)` }}
      >
        {banners.map((banner) => (
          <div
            key={banner.bannerId}
            className="w-full flex-shrink-0 cursor-pointer"
            onClick={() => handleBannerClick(banner)}
          >
            <img src={banner.bannerImg} alt={banner.bannerNm} className="w-full" />
          </div>
        ))}
      </div>

      {/* 이전/다음 버튼 */}
      <button onClick={handlePrev} className="absolute left-2 top-1/2 -translate-y-1/2">
        ◀
      </button>
      <button onClick={handleNext} className="absolute right-2 top-1/2 -translate-y-1/2">
      ▶
      </button>

      {/* 인디케이터 */}
      <div className="absolute bottom-2 left-1/2 -translate-x-1/2 flex gap-2">
        {banners.map((_, idx) => (
          <div
            key={idx}
            className={`w-2 h-2 rounded-full ${idx === currentIndex ? 'bg-white' : 'bg-white/50'}`}
          />
        ))}
      </div>
    </div>
  );
};
```

### 4.3 통계 차트 컴포넌트

```typescript
// frontend/src/components/charts/VisitorChart.tsx
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, Legend } from 'recharts';

interface VisitorChartProps {
  data: ChartPointVO[];
}

export const VisitorChart: React.FC<VisitorChartProps> = ({ data }) => {
  return (
    <LineChart width={800} height={400} data={data}>
      <CartesianGrid strokeDasharray="3 3" />
      <XAxis
        dataKey="date"
        tickFormatter={(value) => new Date(value).toLocaleDateString('ko-KR')}
      />
      <YAxis />
      <Tooltip />
      <Legend />
      <Line
        type="monotone"
        dataKey="value"
        stroke="#8884d8"
        name="방문자 수"
      />
    </LineChart>
  );
};
```

---

## 5. 상태 설계

### 5.1 팝업 상태

```typescript
// frontend/src/stores/popupStore.ts
interface PopupState {
  popups: PopupVO[];
  activePopups: PopupVO[];
  hiddenPopupIds: string[];
}

interface PopupActions {
  loadPopups: () => Promise<void>;
  loadActivePopups: () => Promise<void>;
  hidePopup: (popupId: string) => void;
  insertPopup: (popup: PopupVO) => Promise<void>;
  updatePopup: (popup: PopupVO) => Promise<void>;
  deletePopup: (popupId: string) => Promise<void>;
}
```

### 5.2 배너 상태

```typescript
// frontend/src/stores/bannerStore.ts
interface BannerState {
  banners: BannerVO[];
  bannersByType: Record<string, BannerVO[]>;
}

interface BannerActions {
  loadBanners: () => Promise<void>;
  loadBannersByType: (bannerTy: string) => Promise<void>;
  insertBanner: (banner: FormData) => Promise<void>;
  updateBanner: (banner: FormData) => Promise<void>;
  deleteBanner: (bannerId: string) => Promise<void>;
  updateOrder: (banners: BannerVO[]) => Promise<void>;
}
```

---

## 6. 데이터베이스 설계

### 6.1 테이블 ERD

```
COMTN_POPUP (팝업)
├── POPUP_ID (PK)
├── POPUP_TTL
├── POPUP_CN
├── POPUP_WIDTH
├── POPUP_HEIGHT
├── LEFT_PSTN
├── TOP_PSTN
├── STRT_DT
├── END_DT
├── POPUP_ORDR
└── USE_AT

COMTN_BANNER (배너)
├── BANNER_ID (PK)
├── BANNER_NM
├── BANNER_TY
├── BANNER_IMG (FK → COMTN_FILE_DETAIL)
├── LINK_URL
├── LINK_TY
├── STRT_DT
├── END_DT
├── BANNER_ORDR
└── USE_AT

COMTN_WIDGET (위젯)
├── WIDGET_ID (PK)
├── WIDGET_NM
├── WIDGET_TY_CODE
├── WIDGET_SIZE
├── AREA_PSTN
├── WIDGET_CN (JSON)
└── USE_AT

COMTN_WIDGET_CONFIG (위젯 설정)
├── WIDGET_ID (FK)
├── CONFIG_KEY (PK)
└── CONFIG_VALUE

COMTN_VISIT_LOG (방문자 로그)
├── LOG_ID (PK)
├── VISIT_DT
├── VISIT_TM
├── SESSION_KEY
├── MBER_ID
├── URL
├── REFERRER_URL
├── USER_AGENT
├── DEVICE_TY
├── BROWSER_NM
└── IP_ADDR

COMTN_STATS_SUMMARY (통계 요약)
├── STATS_DT (PK)
├── TOTAL_VISIT
├── UNIQUE_VISIT
├── PAGE_VIEW
├── NEW_MEMBER
└── NEW_POST
```

---

## 7. 보안 설계

### 7.1 팝업/배너 내용 보안

```java
@Component
public class HtmlSanitizer {
    private final Safelist safelist = Safelist.relaxed();

    public String sanitize(String html) {
        return Jsoup.clean(html, safelist);
    }
}
```

### 7.2 통계 접근 제어

```java
@PreAuthorize("hasRole('ADMIN')")
@GetMapping("/api/v1/statistics/selectVisitorStats.do")
public ResponseEntity<?> selectVisitorStats(
    @RequestParam LocalDate startDt,
    @RequestParam LocalDate endDt
) {
    // ...
}
```

---

## 8. 성능 최적화

### 8.1 캐싱 전략

```java
@Cacheable(value = "activePopup", key = "#root.methodName")
public List<PopupVO> selectActivePopup() {
    return popupMapper.selectActivePopup(LocalDateTime.now());
}

@Cacheable(value = "activeBanner", key = "#bannerTy")
public List<BannerVO> selectActiveBanner(String bannerTy) {
    return bannerMapper.selectActiveBanner(bannerTy, LocalDateTime.now());
}
```

### 8.2 통계 배치 처리

```java
@Component
@RequiredArgsConstructor
public class StatisticsBatchJob {
    private final VisitLogMapper visitLogMapper;
    private final StatsSummaryMapper statsSummaryMapper;

    /**
     * 매일 자정에 실행
     * 전날 방문자 로그 집계
     */
    @Scheduled(cron = "0 0 0 * * ?")
    public void aggregateDailyStats() {
        LocalDate yesterday = LocalDate.now().minusDays(1);

        // 방문자 수 집계
        long totalVisit = visitLogMapper.countTotalVisit(yesterday);
        long uniqueVisit = visitLogMapper.countUniqueVisit(yesterday);
        long pageView = visitLogMapper.countPageView(yesterday);

        // 저장 또는 업데이트
        statsSummaryMapper.upsertStatsSummary(
            yesterday,
            totalVisit,
            uniqueVisit,
            pageView
        );
    }
}
```

---

## 9. 의존성 그래프

### 9.1 시스템 아키텍처

```mermaid
graph TB
    subgraph Frontend
        PopupList[PopupList.tsx]
        PopupForm[PopupForm.tsx]
        BannerList[BannerList.tsx]
        BannerSlider[BannerSlider.tsx]
        WidgetManager[WidgetManager.tsx]
        StatisticsChart[StatisticsChart.tsx]
    end

    subgraph Backend
        PopupService[PopupService]
        BannerService[BannerService]
        WidgetService[WidgetService]
        StatisticsService[StatisticsService]
    end

    subgraph DataLayer
        PopupMapper[PopupMapper]
        BannerMapper[BannerMapper]
        WidgetMapper[WidgetMapper]
        VisitLogMapper[VisitLogMapper]
    end

    subgraph Database
        COMTN_POPUP[(COMTN_POPUP)]
        COMTN_BANNER[(COMTN_BANNER)]
        COMTN_WIDGET[(COMTN_WIDGET)]
        COMTN_VISIT_LOG[(COMTN_VISIT_LOG)]
    end

    Frontend -->|REST API| Backend
    Backend -->|MyBatis| DataLayer
    DataLayer -->|JDBC| Database

    PopupService --> PopupMapper
    BannerService --> BannerMapper
    WidgetService --> WidgetMapper
    StatisticsService --> VisitLogMapper
```

### 9.2 서비스 간 의존성

```mermaid
graph LR
    A[PopupService] --> B[CookieService]
    A --> C[HtmlSanitizer]
    D[BannerService] --> E[FileStorageService]
    F[WidgetService] --> G[NoticeWidgetService]
    F --> H[ScheduleWidgetService]
    I[StatisticsService] --> J[VisitLogMapper]
    I --> K[StatsSummaryMapper]
```
