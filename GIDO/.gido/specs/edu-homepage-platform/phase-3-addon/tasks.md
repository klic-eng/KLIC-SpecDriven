# Phase 3: 부가 기능 시스템 - 구현 작업

---
spec_id: "edu-homepage-platform/phase-3-addon"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"
phase: "tasks"
---

## 1. 작업 목록

### Week 1: 팝업/배너 관리

| ID | 작업 | 상세 | 우선순위 | 의존 |
|----|------|------|----------|------|
| T3-001 | 팝업 테이블 생성 | COMTN_POPUP DDL | P1 | - |
| T3-002 | PopupMapper 구현 | MyBatis 매퍼 | P1 | T3-001 |
| T3-003 | PopupService 구현 | CRUD, 노출 제어 | P1 | T3-002 |
| T3-004 | 팝� API 컨트롤러 | REST API | P1 | T3-003 |
| T3-005 | CookieService 구현 | "오늘 하루 보지 않기" | P1 | - |
| T3-006 | 배너 테이블 생성 | COMTN_BANNER DDL | P1 | - |
| T3-007 | BannerMapper 구현 | MyBatis 매퍼 | P1 | T3-006 |
| T3-008 | BannerService 구현 | CRUD, 슬라이드 | P1 | T3-007 |
| T3-009 | 배너 API 컨트롤러 | REST API (Multipart) | P1 | T3-008 |
| T3-010 | React 팝� 관리 UI | 리스트, 폼 | P1 | T3-004 |
| T3-011 | React 배너 관리 UI | 리스트, 폼, 순서 변경 | P1 | T3-009 |
| T3-012 | Popup 컴포넌트 | 표시, 닫기, 숨김 | P1 | T3-010 |
| T3-013 | BannerSlider 컴포넌트 | 슬라이드, 자동 재생 | P1 | T3-011 |

### Week 2: 위젯/통계

| ID | 작업 | 상세 | 우선순위 | 의존 |
|----|------|------|----------|------|
| T3-101 | 위젯 테이블 생성 | COMTN_WIDGET, COMTN_WIDGET_CONFIG | P2 | - |
| T3-102 | WidgetMapper 구현 | MyBatis 매퍼 | P2 | T3-101 |
| T3-103 | WidgetService 구현 | CRUD, 데이터 조회 | P2 | T3-102 |
| T3-104 | NoticeWidgetService 구현 | 공지사항 위젯 | P2 | T3-103 |
| T3-105 | ScheduleWidgetService 구현 | 일정 위젯 | P2 | T3-103 |
| T3-106 | 위젯 API 컨트롤러 | REST API | P2 | T3-103 |
| T3-107 | 방문자 로그 테이블 | COMTN_VISIT_LOG | P2 | - |
| T3-108 | StatsSummary 테이블 | COMTN_STATS_SUMMARY | P2 | - |
| T3-109 | VisitLogService 구현 | 로깅 인터셉터 | P2 | T3-107 |
| T3-110 | StatisticsService 구현 | 통계 집계 | P2 | T3-108 |
| T3-111 | 통계 배치 작업 | 일별 집계 스케줄러 | P2 | T3-110 |
| T3-112 | 통계 API 컨트롤러 | REST API | P2 | T3-110 |
| T3-113 | React 위젯 관리 UI | 리스트, 폼, 레이아웃 에디터 | P2 | T3-106 |
| T3-114 | 위젯 컴포넌트들 | Notice, Schedule, Meal, Gallery | P2 | T3-113 |
| T3-115 | React 대시보드 UI | 차트 표시 | P2 | T3-112 |

---

## 2. 작업 상세

### T3-001: 팝업 테이블 생성

```sql
-- migration/V3__create_popup_table.sql
CREATE TABLE COMTN_POPUP (
    POPUP_ID        VARCHAR(20)     PRIMARY KEY,
    POPUP_TTL       VARCHAR(100)    NOT NULL,
    POPUP_CN        TEXT            NOT NULL,
    POPUP_WIDTH     INT             NOT NULL DEFAULT 400,
    POPUP_HEIGHT    INT             NOT NULL DEFAULT 300,
    LEFT_PSTN       INT             NOT NULL DEFAULT 100,
    TOP_PSTN        INT             NOT NULL DEFAULT 100,
    STRT_DT         TIMESTAMP       NOT NULL,
    END_DT          TIMESTAMP       NOT NULL,
    POPUP_ORDR      INT             NOT NULL DEFAULT 0,
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

CREATE INDEX IDX_POPUP_PERIOD ON COMTN_POPUP(STRT_DT, END_DT, USE_AT);
CREATE INDEX IDX_POPUP_ORDR ON COMTN_POPUP(USE_AT, POPUP_ORDR);

COMMENT ON TABLE COMTN_POPUP IS '팝업 테이블';
COMMENT ON COLUMN COMTN_POPUP.POPUP_ID IS '팝업 ID';
COMMENT ON COLUMN COMTN_POPUP.POPUP_TTL IS '팝업 제목';
COMMENT ON COLUMN COMTN_POPUP.POPUP_CN IS '팝업 내용 (HTML)';
COMMENT ON COLUMN COMTN_POPUP.POPUP_WIDTH IS '팝업 너비 (px)';
COMMENT ON COLUMN COMTN_POPUP.POPUP_HEIGHT IS '팝업 높이 (px)';
COMMENT ON COLUMN COMTN_POPUP.LEFT_PSTN IS '왼쪽 위치 (px)';
COMMENT ON COLUMN COMTN_POPUP.TOP_PSTN IS '위쪽 위치 (px)';
COMMENT ON COLUMN COMTN_POPUP.STRT_DT IS '시작일시';
COMMENT ON COLUMN COMTN_POPUP.END_DT IS '종료일시';
COMMENT ON COLUMN COMTN_POPUP.POPUP_ORDR IS '표시 순서';
COMMENT ON COLUMN COMTN_POPUP.USE_AT IS '사용여부 (Y/N)';
```

**인수 조건**:
- [ ] 테이블 생성 성공
- [ ] 인덱스 생성 성공
- [ ] 코멘트 추가 완료

---

### T3-002: PopupMapper 구현

**파일**: `src/main/java/egovframework/edu/popup/mapper/PopupMapper.java`

```java
package egovframework.edu.popup.mapper;

import org.apache.ibatis.annotations.Mapper;
import org.apache.ibatis.annotations.Param;
import egovframework.edu.popup.vo.PopupVO;
import java.time.LocalDateTime;
import java.util.List;

@Mapper
public interface PopupMapper {
    /**
     * 팝업 목록 조회
     */
    List<PopupVO> selectPopupList(PopupVO popupVO);

    /**
     * 팝업 상세 조회
     */
    PopupVO selectPopup(@Param("popupId") String popupId);

    /**
     * 노출 중인 팝업 목록 조회
     */
    List<PopupVO> selectActivePopup(@Param("currentDt") LocalDateTime currentDt);

    /**
     * 팝업 등록
     */
    int insertPopup(PopupVO popupVO);

    /**
     * 팝업 수정
     */
    int updatePopup(PopupVO popupVO);

    /**
     * 팝업 삭제
     */
    int deletePopup(@Param("popupId") String popupId);

    /**
     * 팝업 순서 수정
     */
    int updatePopupOrder(PopupVO popupVO);
}
```

**파일**: `src/main/resources/mapper/popup/PopupMapper.xml`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE mapper PUBLIC "-//mybatis.org//DTD Mapper 3.0//EN"
    "http://mybatis.org/dtd/mybatis-3-mapper.dtd">
<mapper namespace="egovframework.edu.popup.mapper.PopupMapper">

    <sql id="popupSelectList">
        SELECT  POPUP_ID,
                POPUP_TTL,
                POPUP_CN,
                POPUP_WIDTH,
                POPUP_HEIGHT,
                LEFT_PSTN,
                TOP_PSTN,
                STRT_DT,
                END_DT,
                POPUP_ORDR,
                USE_AT,
                FRST_REGIST_DT,
                LAST_UPDT_DT
        FROM    COMTN_POPUP
    </sql>

    <select id="selectPopupList" resultType="egovframework.edu.popup.vo.PopupVO">
        <include refid="popupSelectList" />
        <where>
            <if test="searchType == 'ttl' and keyword != null and keyword != ''">
                AND POPUP_TTL LIKE CONCAT('%', #{keyword}, '%')
            </if>
            <if test="searchType == 'useAt' and keyword != null and keyword != ''">
                AND USE_AT = #{keyword}
            </if>
        </where>
        ORDER BY POPUP_ORDR ASC
    </select>

    <select id="selectPopup" resultType="egovframework.edu.popup.vo.PopupVO">
        <include refid="popupSelectList" />
        WHERE POPUP_ID = #{popupId}
    </select>

    <select id="selectActivePopup" resultType="egovframework.edu.popup.vo.PopupVO">
        <include refid="popupSelectList" />
        WHERE USE_AT = 'Y'
          AND STRT_DT &lt;= #{currentDt}
          AND END_DT &gt;= #{currentDt}
        ORDER BY POPUP_ORDR ASC
    </select>

    <insert id="insertPopup" parameterType="egovframework.edu.popup.vo.PopupVO">
        INSERT INTO COMTN_POPUP (
            POPUP_ID, POPUP_TTL, POPUP_CN, POPUP_WIDTH, POPUP_HEIGHT,
            LEFT_PSTN, TOP_PSTN, STRT_DT, END_DT, POPUP_ORDR, USE_AT
        ) VALUES (
            #{popupId}, #{popupTtl}, #{popupCn}, #{popupWidth}, #{popupHeight},
            #{leftPstn}, #{topPstn}, #{strtDt}, #{endDt}, #{popupOrdr}, #{useAt}
        )
    </insert>

    <update id="updatePopup" parameterType="egovframework.edu.popup.vo.PopupVO">
        UPDATE COMTN_POPUP
        SET  POPUP_TTL = #{popupTtl},
             POPUP_CN = #{popupCn},
             POPUP_WIDTH = #{popupWidth},
             POPUP_HEIGHT = #{popupHeight},
             LEFT_PSTN = #{leftPstn},
             TOP_PSTN = #{topPstn},
             STRT_DT = #{strtDt},
             END_DT = #{endDt},
             POPUP_ORDR = #{popupOrdr},
             USE_AT = #{useAt},
             LAST_UPDT_DT = CURRENT_TIMESTAMP
        WHERE POPUP_ID = #{popupId}
    </update>

    <delete id="deletePopup">
        DELETE FROM COMTN_POPUP
        WHERE POPUP_ID = #{popupId}
    </delete>

</mapper>
```

**인수 조건**:
- [ ] selectPopupList: 검색 조건 동작
- [ ] selectActivePopup: 현재 시간 기준 필터링
- [ ] 단위 테스트 통과

---

### T3-003: PopupService 구현

**파일**: `src/main/java/egovframework/edu/popup/service/PopupService.java`

```java
package egovframework.edu.popup.service;

import egovframework.edu.popup.mapper.PopupMapper;
import egovframework.edu.popup.vo.PopupVO;
import egovframework.edu.common.service.CookieService;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;
import java.util.stream.Collectors;

@Service
@RequiredArgsConstructor
@Transactional
public class PopupService {

    private final PopupMapper popupMapper;
    private final CookieService cookieService;
    private final HtmlSanitizer htmlSanitizer;

    /**
     * 팝업 목록 조회
     */
    public List<PopupVO> selectPopupList(PopupVO popupVO) {
        return popupMapper.selectPopupList(popupVO);
    }

    /**
     * 팝업 상세 조회
     */
    public PopupVO selectPopup(String popupId) {
        return popupMapper.selectPopup(popupId);
    }

    /**
     * 노출 중인 팝업 목록 조회
     */
    public List<PopupVO> selectActivePopup() {
        return popupMapper.selectActivePopup(LocalDateTime.now());
    }

    /**
     * 사용자에게 표시할 팝업 목록 조회
     * - 숨겨진 팝업 필터링
     */
    public List<PopupVO> selectVisiblePopup(String sessionId, String mberId) {
        List<PopupVO> activePopups = selectActivePopup();
        List<String> hiddenPopupIds = cookieService.getHiddenPopupIds(sessionId, mberId);

        return activePopups.stream()
            .filter(popup -> !hiddenPopupIds.contains(popup.getPopupId()))
            .collect(Collectors.toList());
    }

    /**
     * 팝업 등록
     */
    public int insertPopup(PopupVO popupVO) {
        // HTML sanitize
        popupVO.setPopupCn(htmlSanitizer.sanitize(popupVO.getPopupCn()));

        // POPUP_ID 생성 (POPUP + YYYYMMDD + 3자 순번)
        String popupId = generatePopupId();
        popupVO.setPopupId(popupId);

        return popupMapper.insertPopup(popupVO);
    }

    /**
     * 팝업 수정
     */
    public int updatePopup(PopupVO popupVO) {
        // HTML sanitize
        popupVO.setPopupCn(htmlSanitizer.sanitize(popupVO.getPopupCn()));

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

    /**
     * POPUP_ID 생성
     */
    private String generatePopupId() {
        String dateStr = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd"));

        // 동일한 날짜의 최대 순번 조회
        String maxId = popupMapper.selectMaxPopupId(dateStr + "%");
        int seq = 1;

        if (maxId != null && maxId.length() == 12) {
            seq = Integer.parseInt(maxId.substring(9)) + 1;
        }

        return String.format("POPUP%s%03d", dateStr, seq);
    }
}
```

**인수 조건**:
- [ ] selectVisiblePopup: 숨겨진 팝업 필터링 동작
- [ ] insertPopup: HTML sanitize 적용
- [ ] hidePopup: 쿠키/로컬 스토리지 저장
- [ ] 단위 테스트 커버리지 80% 이상

---

### T3-010: React 팝업 관리 UI

**파일**: `frontend/src/pages/admin/popup/PopupListPage.tsx`

```typescript
import { useEffect, useState } from 'react';
import { usePopupStore } from '@/stores/popupStore';

export const PopupListPage: React.FC = () => {
  const { popups, loadPopups, deletePopup } = usePopupStore();
  const [searchType, setSearchType] = useState<'ttl' | 'useAt'>('ttl');
  const [keyword, setKeyword] = useState('');

  useEffect(() => {
    loadPopups();
  }, []);

  const handleSearch = () => {
    loadPopups({ searchType, keyword });
  };

  const handleDelete = async (popupId: string) => {
    if (confirm('삭제하시겠습니까?')) {
      await deletePopup(popupId);
    }
  };

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-6">팝업 관리</h1>

      {/* 검색 폼 */}
      <div className="flex gap-4 mb-6">
        <select
          value={searchType}
          onChange={(e) => setSearchType(e.target.value as any)}
          className="border rounded px-3 py-2"
        >
          <option value="ttl">제목</option>
          <option value="useAt">사용여부</option>
        </select>
        <input
          type="text"
          value={keyword}
          onChange={(e) => setKeyword(e.target.value)}
          className="border rounded px-3 py-2 flex-1"
          placeholder="검색어 입력"
        />
        <button
          onClick={handleSearch}
          className="bg-blue-500 text-white px-4 py-2 rounded"
        >
          검색
        </button>
        <a
          href="/admin/popup/insert"
          className="bg-green-500 text-white px-4 py-2 rounded"
        >
          팝업 등록
        </a>
      </div>

      {/* 팝업 목록 테이블 */}
      <table className="w-full border-collapse">
        <thead>
          <tr className="bg-gray-100">
            <th className="border p-2">ID</th>
            <th className="border p-2">제목</th>
            <th className="border p-2">노출 기간</th>
            <th className="border p-2">크기</th>
            <th className="border p-2">순서</th>
            <th className="border p-2">사용여부</th>
            <th className="border p-2">관리</th>
          </tr>
        </thead>
        <tbody>
          {popups.map((popup) => (
            <tr key={popup.popupId}>
              <td className="border p-2">{popup.popupId}</td>
              <td className="border p-2">{popup.popupTtl}</td>
              <td className="border p-2">
                {popup.strtDt} ~ {popup.endDt}
              </td>
              <td className="border p-2">
                {popup.popupWidth} x {popup.popupHeight}
              </td>
              <td className="border p-2">{popup.popupOrdr}</td>
              <td className="border p-2">
                {popup.useAt === 'Y' ? '사용' : '중지'}
              </td>
              <td className="border p-2">
                <a
                  href={`/admin/popup/edit/${popup.popupId}`}
                  className="text-blue-500 mr-2"
                >
                  수정
                </a>
                <button
                  onClick={() => handleDelete(popup.popupId)}
                  className="text-red-500"
                >
                  삭제
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
```

**인수 조건**:
- [ ] 팝업 목록 표시
- [ ] 검색 기능 동작
- [ ] 삭제 확인 모달
- [ ] 페이지네이션

---

### T3-115: React 대시보드 UI

**파일**: `frontend/src/pages/admin/dashboard/DashboardPage.tsx`

```typescript
import { useEffect, useState } from 'react';
import { useStatisticsStore } from '@/stores/statisticsStore';
import { VisitorChart } from '@/components/charts/VisitorChart';
import { PostChart } from '@/components/charts/PostChart';
import { MemberChart } from '@/components/charts/MemberChart';
import { DevicePieChart } from '@/components/charts/DevicePieChart';
import { PageRankingChart } from '@/components/charts/PageRankingChart';

export const DashboardPage: React.FC = () => {
  const [startDt, setStartDt] = useState(
    new Date(Date.now() - 30 * 24 * 60 * 60 * 1000)
      .toISOString()
      .split('T')[0]
  );
  const [endDt, setEndDt] = useState(new Date().toISOString().split('T')[0]);

  const {
    visitorStats,
    postStats,
    memberStats,
    deviceStats,
    pageRanking,
    loadVisitorStats,
    loadPostStats,
    loadMemberStats,
    loadDeviceStats,
    loadPageRanking,
  } = useStatisticsStore();

  useEffect(() => {
    loadVisitorStats(startDt, endDt);
    loadPostStats(startDt, endDt);
    loadMemberStats(startDt, endDt);
    loadDeviceStats(startDt, endDt);
    loadPageRanking(startDt, endDt, 10);
  }, [startDt, endDt]);

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-6">관리자 대시보드</h1>

      {/* 기간 선택 */}
      <div className="flex gap-4 mb-6">
        <input
          type="date"
          value={startDt}
          onChange={(e) => setStartDt(e.target.value)}
          className="border rounded px-3 py-2"
        />
        <span>~</span>
        <input
          type="date"
          value={endDt}
          onChange={(e) => setEndDt(e.target.value)}
          className="border rounded px-3 py-2"
        />
      </div>

      {/* 요약 카드 */}
      <div className="grid grid-cols-4 gap-4 mb-6">
        <div className="bg-blue-500 text-white p-4 rounded">
          <div className="text-sm">총 방문자</div>
          <div className="text-2xl font-bold">
            {visitorStats?.totalVisit.toLocaleString()}
          </div>
        </div>
        <div className="bg-green-500 text-white p-4 rounded">
          <div className="text-sm">순 방문자</div>
          <div className="text-2xl font-bold">
            {visitorStats?.uniqueVisit.toLocaleString()}
          </div>
        </div>
        <div className="bg-purple-500 text-white p-4 rounded">
          <div className="text-sm">게시글 수</div>
          <div className="text-2xl font-bold">
            {postStats?.totalPost.toLocaleString()}
          </div>
        </div>
        <div className="bg-orange-500 text-white p-4 rounded">
          <div className="text-sm">신규 회원</div>
          <div className="text-2xl font-bold">
            {memberStats?.totalMember.toLocaleString()}
          </div>
        </div>
      </div>

      {/* 차트 영역 */}
      <div className="grid grid-cols-2 gap-6">
        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">일별 방문자</h2>
          <VisitorChart data={visitorStats?.dailyVisits || []} />
        </div>

        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">접속 기기</h2>
          <DevicePieChart data={deviceStats} />
        </div>

        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">일별 게시글</h2>
          <PostChart data={postStats?.dailyPosts || []} />
        </div>

        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">일별 회원 가입</h2>
          <MemberChart data={memberStats?.dailyMembers || []} />
        </div>
      </div>

      {/* 페이지 랭킹 */}
      <div className="border rounded p-4 mt-6">
        <h2 className="text-lg font-bold mb-4">페이지 TOP 10</h2>
        <PageRankingChart data={pageRanking || []} />
      </div>
    </div>
  );
};
```

**인수 조건**:
- [ ] 기간 선택 동작
- [ ] 요약 카드 표시
- [ ] 차트 렌더링
- [ ] 데이터 로딩 상태

---

## 3. 테스트 계획

### 3.1 단위 테스트

```java
// src/test/java/egovframework/edu/popup/service/PopupServiceTest.java
@SpringBootTest
@Transactional
class PopupServiceTest {

    @Autowired
    private PopupService popupService;

    @Test
    @DisplayName("팝업 목록 조회")
    void testSelectPopupList() {
        // Given
        PopupVO popupVO = new PopupVO();
        popupVO.setSearchType("ttl");
        popupVO.setKeyword("공지");

        // When
        List<PopupVO> result = popupService.selectPopupList(popupVO);

        // Then
        assertThat(result).isNotEmpty();
    }

    @Test
    @DisplayName("노출 중인 팝업 조회")
    void testSelectActivePopup() {
        // Given
        // 테스트 데이터: 현재 시간이 STRT_DT ~ END_DT 사이인 팝업

        // When
        List<PopupVO> result = popupService.selectActivePopup();

        // Then
        assertThat(result).isNotEmpty();
        result.forEach(popup -> {
            LocalDateTime now = LocalDateTime.now();
            assertThat(popup.getStrtDt()).isBeforeOrEqualTo(now);
            assertThat(popup.getEndDt()).isAfterOrEqualTo(now);
            assertThat(popup.getUseAt()).isEqualTo("Y");
        });
    }

    @Test
    @DisplayName("오늘 하루 보지 않기")
    void testHidePopup() {
        // Given
        String popupId = "POPUP20260127001";
        String sessionId = "session-123";

        // When
        popupService.hidePopup(popupId, sessionId, null);

        // Then
        List<String> hiddenIds = cookieService.getHiddenPopupIds(sessionId, null);
        assertThat(hiddenIds).contains(popupId);
    }
}
```

### 3.2 통합 테스트

```java
// src/test/java/egovframework/edu/popup/integration/PopupIntegrationTest.java
@SpringBootTest(webEnvironment = RANDOM_PORT)
@AutoConfigureMockMvc
class PopupIntegrationTest {

    @Autowired
    private MockMvc mockMvc;

    @Test
    @WithMockUser(username = "admin", roles = "ADMIN")
    @DisplayName("팝업 관리 API 통합 테스트")
    void testPopupCrud() throws Exception {
        // 등록
        MvcResult result = mockMvc.perform(post("/api/v1/popup/insertPopup.do")
            .contentType(MediaType.APPLICATION_JSON)
            .content("""
                {
                    "popupTtl": "테스트 팝업",
                    "popupCn": "<p>팝업 내용</p>",
                    "popupWidth": 400,
                    "popupHeight": 300,
                    "leftPstn": 100,
                    "topPstn": 100,
                    "strtDt": "2026-01-27T00:00:00",
                    "endDt": "2026-12-31T23:59:59",
                    "popupOrdr": 1,
                    "useAt": "Y"
                }
                """))
            .andExpect(status().isCreated())
            .andReturn();

        // 목록 조회
        mockMvc.perform(get("/api/v1/popup/selectPopupList.do"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$").isArray());

        // 수정
        mockMvc.perform(put("/api/v1/popup/updatePopup.do")
            .contentType(MediaType.APPLICATION_JSON)
            .content("""
                {
                    "popupId": "POPUP20260127001",
                    "popupTtl": "수정된 팝업"
                }
                """))
            .andExpect(status().isOk());

        // 삭제
        mockMvc.perform(delete("/api/v1/popup/deletePopup.do")
            .param("popupId", "POPUP20260127001"))
            .andExpect(status().isOk());
    }
}
```

### 3.3 E2E 테스트

```typescript
// frontend/src/e2e/popup.spec.ts
import { test, expect } from '@playwright/test';

test.describe('팝업 관리', () => {
  test.beforeEach(async ({ page }) => {
    // 관리자 로그인
    await page.goto('/login');
    await page.fill('input[name="mberId"]', 'admin');
    await page.fill('input[name="password"]', 'admin123!');
    await page.click('button[type="submit"]');
  });

  test('팝� 목록 조회', async ({ page }) => {
    await page.goto('/admin/popup');
    await expect(page.locator('h1')).toContainText('팝업 관리');
    await expect(page.locator('table tbody tr')).toHaveCountGreaterThan(0);
  });

  test('팝업 등록', async ({ page }) => {
    await page.goto('/admin/popup/insert');

    // 폼 작성
    await page.fill('input[name="popupTtl"]', 'E2E 테스트 팝업');
    await page.fill('input[name="popupWidth"]', '500');
    await page.fill('input[name="popupHeight"]', '400');
    await page.fill('input[name="strtDt"]', '2026-01-27T00:00');
    await page.fill('input[name="endDt"]', '2026-12-31T23:59');

    // 저장
    await page.click('button[type="submit"]');

    // 성공 메시지 확인
    await expect(page.locator('.toast-success')).toBeVisible();
  });

  test('팝업 삭제', async ({ page }) => {
    await page.goto('/admin/popup');

    // 첫 번째 행의 삭제 버튼 클릭
    await page.click('table tbody tr:first-child button:text("삭제")');

    // 확인 다이얼로그
    await page.on('dialog', dialog => dialog.accept());

    // 성공 메시지 확인
    await expect(page.locator('.toast-success')).toBeVisible();
  });
});
```

---

## 4. 완료 기준

### 4.1 기능 완료

- [ ] 모든 API 단위 테스트 통과
- [ ] 모든 Service 단위 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과
- [ ] 통합 테스트 통과

### 4.2 코드 품질

- [ ] 테스트 커버리지 80% 이상
- [ ] 린트 경고 0개
- [ ] TypeScript strict 모드 통과
- [ ] 코드 리뷰 완료

### 4.3 성능

- [ ] 팝업 API 응답 시간 < 200ms
- [ ] 배너 슬라이드 부드름 없음
- [ ] 통계 쿼리 최적화 (인덱스 사용)

### 4.4 보안

- [ ] HTML sanitize 적용
- [ ] 관리자 권한 검증
- [ ] SQL Injection 방지
- [ ] XSS 방지

---

## 5. 의존 관계

```
T3-001 (테이블 생성)
  ↓
T3-002 (Mapper)
  ↓
T3-003 (Service)
  ↓
T3-004 (API) → T3-010 (React UI) → T3-012 (Popup 컴포넌트)

T3-006 (테이블 생성)
  ↓
T3-007 (Mapper)
  ↓
T3-008 (Service)
  ↓
T3-009 (API) → T3-011 (React UI) → T3-013 (BannerSlider)
```
