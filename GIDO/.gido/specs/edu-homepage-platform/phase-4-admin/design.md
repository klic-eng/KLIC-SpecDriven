# Phase 4: 관리/운영 시스템 - 설계 문서

---
spec_id: "edu-homepage-platform/phase-4-admin"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"
phase: "design"
---

## 1. 아키텍처 설계

### 1. 시스템 아키텍처

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         Frontend (React 19)                      │
├─────────────────────────────────────────────────────────────────────────┤
│  System Management  │  Backup Management  │  Admin Main             │
│  ┌──────────────┐   │  ┌──────────────┐    │  ┌──────────────┐   │
│  │ SystemList   │   │  │ BackupList   │    │  │ Dashboard   │   │
│  │ SystemForm   │   │  │ BackupForm   │    │  │ NoticeList  │   │
│  │ DomainList   │   │  │ ScheduleList │    │  │ NoticeForm  │   │
│  └──────────────┘   │  └──────────────┘    │  └──────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                      API Gateway (Spring MVC)                   │
├─────────────────────────────────────────────────────────────────────────┤
│  SystemService  │  BackupService  │  AdminService  │  SchedulerService   │
├─────────────────────────────────────────────────────────────────────────┤
│                      Service Layer                              │
├─────────────────────────────────────────────────────────────────────────┤
│  SystemMapper  │  BackupMapper    │  AdminMapper   │                     │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                      Data Access Layer                          │
├─────────────────────────────────────────────────────────────────────────┤
│  PostgreSQL / Tibero                                            │
│  Backup Files (File System / S3)                                   │
└─────────────────────────────────────────────────────────────────────────┘
```

### 1.2 모듈 구성

| 모듈 | 패키지 | 책임 |
|------|--------|------|
| SystemService | egovframework.edu.system.service | 시스템/도메인 CRUD |
| BackupService | egovframework.edu.backup.service | 백업/복원, 스케줄 |
| AdminService | egovframework.edu.admin.service | 관리자 메인, 공지사항 |
| SchedulerService | egovframework.edu.scheduler.service | 백업 스케줄 실행 |

---

## 2. 클래스 설계

### 2.1 시스템 관리

#### SystemService

```java
package egovframework.edu.system.service;

@Service
@RequiredArgsConstructor
@Transactional
public class SystemService {
    private final SystemMapper systemMapper;
    private final DomainMapper domainMapper;
    private final DataInitService dataInitService;

    /**
     * 시스템 목록 조회
     */
    public List<SystemVO> selectSystemList(SystemVO systemVO) {
        return systemMapper.selectSystemList(systemVO);
    }

    /**
     * 시스템 상세 조회
     */
    public SystemDetailVO selectSystemDetail(String sysId) {
        SystemVO system = systemMapper.selectSystem(sysId);
        List<DomainVO> domains = domainMapper.selectDomainList(sysId);

        return SystemDetailVO.builder()
            .system(system)
            .domains(domains)
            .build();
    }

    /**
     * 시스템 등록
     */
    public int insertSystem(SystemVO systemVO) {
        // ID 중복 체크
        if (systemMapper.selectSystemIdCount(systemVO.getSysId()) > 0) {
            throw new DuplicateSystemIdException(systemVO.getSysId());
        }

        // 시스템 등록
        int count = systemMapper.insertSystem(systemVO);

        // 초기 데이터 생성
        dataInitService.initializeSystemData(systemVO.getSysId());

        return count;
    }

    /**
     * 시스템 수정
     */
    public int updateSystem(SystemVO systemVO) {
        return systemMapper.updateSystem(systemVO);
    }

    /**
     * 시스템 삭제
     */
    @Transactional
    public int deleteSystem(String sysId) {
        // 관련 데이터 확인
        long dataCount = systemMapper.countSystemData(sysId);
        if (dataCount > 0) {
            throw new HasDataException(sysId, dataCount);
        }

        // 도메인 먼저 삭제
        domainMapper.deleteDomainBySysId(sysId);

        // 시스템 삭제
        return systemMapper.deleteSystem(sysId);
    }

    /**
     * 현재 시스템 정보 조회
     */
    public SystemInfoVO selectSystemInfo() {
        String sysId = SystemContext.getCurrentSystemId();
        return systemMapper.selectSystem(sysId);
    }
}
```

#### DataInitService

```java
package egovframework.edu.system.service;

@Service
@RequiredArgsConstructor
public class DataInitService {
    private final MenuMapper menuMapper;
    private final AuthorityMapper authorityMapper;
    private final BoardMapper boardMapper;

    /**
     * 시스템 초기 데이터 생성
     */
    public void initializeSystemData(String sysId) {
        // 기본 메뉴 생성
        createDefaultMenus(sysId);

        // 기본 권한 생성
        createDefaultAuthorities(sysId);

        // 기본 게시판 생성
        createDefaultBoards(sysId);
    }

    private void createDefaultMenus(String sysId) {
        List<MenuVO> defaultMenus = Arrays.asList(
            createMenu(sysId, "ROOT", "루트", null, 1, "Y"),
            createMenu(sysId, "M001", "홈", "ROOT", 1, "Y"),
            createMenu(sysId, "M002", "학교소개", "ROOT", 2, "Y")
        );

        for (MenuVO menu : defaultMenus) {
            menuMapper.insertMenu(menu);
        }
    }

    private void createDefaultAuthorities(String sysId) {
        // 총관리자, 관리자, 일반사용자 권한 생성
        List<String> authorities = Arrays.asList(
            "ROLE_SUPER_ADMIN",
            "ROLE_ADMIN",
            "ROLE_USER"
        );

        for (String auth : authorities) {
            authorityMapper.insertAuthorityIfNotExists(sysId, auth);
        }
    }

    private void createDefaultBoards(String sysId) {
        // 공지사항, 자유게시판 기본 생성
        BoardVO noticeBoard = createBoard(sysId, "NOTICE", "공지사항", "GENERAL");
        BoardVO freeBoard = createBoard(sysId, "FREE", "자유게시판", "GENERAL");

        boardMapper.insertBoard(noticeBoard);
        boardMapper.insertBoard(freeBoard);
    }
}
```

---

### 2.2 백업/복원 관리

#### BackupService

```java
package egovframework.edu.backup.service;

@Service
@RequiredArgsConstructor
public class BackupService {
    private final BackupMapper backupMapper;
    private final FileStorageService fileStorageService;
    private final Encryptor encryptor;

    /**
     * 전체 백업
     */
    @Transactional
    public BackupVO totalBackup(String backupNm) {
        // 백업 ID 생성
        String backupId = generateBackupId();

        // 백업 파일 경로 생성
        String filePath = String.format("/backup/%s/%s.sql",
            LocalDate.now(), backupId + ".sql");

        // 백업 실행
        BackupExecutionResult result = executeTotalBackup(filePath);

        // 백업 정보 저장
        BackupVO backupVO = BackupVO.builder()
            .backupId(Long.parseLong(backupId))
            .backupNm(backupNm)
            .backupTy("total")
            .filePath(filePath)
            .fileSize(result.getFileSize())
            .backupDt(LocalDateTime.now())
            .sysId(SystemContext.getCurrentSystemId())
            .build();

        backupMapper.insertBackup(backupVO);

        return backupVO;
    }

    /**
     * 테이블별 백업
     */
    @Transactional
    public BackupVO tableBackup(String backupNm, List<String> tableNames) {
        String backupId = generateBackupId();
        String filePath = String.format("/backup/%s/%s.sql",
            LocalDate.now(), backupId + ".sql");

        // 백업 실행
        BackupExecutionResult result = executeTableBackup(filePath, tableNames);

        BackupVO backupVO = BackupVO.builder()
            .backupId(Long.parseLong(backupId))
            .backupNm(backupNm)
            .backupTy("table")
            .filePath(filePath)
            .fileSize(result.getFileSize())
            .tableList(tableNames)
            .backupDt(LocalDateTime.now())
            .sysId(SystemContext.getCurrentSystemId())
            .build();

        backupMapper.insertBackup(backupVO);

        return backupVO;
    }

    /**
     * 전체 복원
     */
    @Transactional
    public RestoreResult totalRestore(Long backupId, MultipartFile backupFile) {
        // 백업 파일 업로드
        String filePath = fileStorageService.uploadBackupFile(backupFile);

        // 파일 검증
        validateBackupFile(filePath);

        // 복원 실행
        RestoreResult result = executeTotalRestore(filePath);

        // 복원 이력 기록
        backupMapper.insertRestoreHistory(RestoreHistoryVO.builder()
            .backupId(backupId)
            .restoreTy("total")
            .result(result.isSuccess() ? "SUCCESS" : "FAIL")
            .error(result.getErrorMsg())
            .restoreDt(LocalDateTime.now())
            .build());

        return result;
    }

    /**
     * 테이블별 복원
     */
    @Transactional
    public RestoreResult tableRestore(Long backupId, List<String> tableNames) {
        // 백업 파일 조회
        BackupVO backup = backupMapper.selectBackup(backupId);

        // 복원 실행
        RestoreResult result = executeTableRestore(backup.getFilePath(), tableNames);

        return result;
    }

    /**
     * 백업 ID 생성
     */
    private String generateBackupId() {
        String dateStr = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd"));
        Long maxId = backupMapper.selectMaxBackupId(dateStr + "%");
        return String.format("%s%03d", dateStr, (maxId != null ? maxId + 1 : 1));
    }

    /**
     * 전체 백업 실행
     */
    private BackupExecutionResult executeTotalBackup(String filePath) {
        // pg_dump 명령어 실행
        ProcessBuilder pb = new ProcessBuilder(
            "pg_dump",
            "-h", getDbHost(),
            "-U", getDbUser(),
            "-d", getDbName(),
            "-F", "c",  -- clean 데이터만
            "-f", filePath
        );

        try {
            Process process = pb.start();
            int exitCode = process.waitFor();

            File file = new File(filePath);
            long fileSize = file.length();

            return BackupExecutionResult.builder()
                .success(exitCode == 0)
                .filePath(filePath)
                .fileSize(fileSize)
                .build();

        } catch (Exception e) {
            throw new BackupException("백업 실패", e);
        }
    }

    /**
     * 파일 검증
     */
    private void validateBackupFile(String filePath) {
        // 파일 존재 확인
        File file = new File(filePath);
        if (!file.exists()) {
            throw new BackupFileNotFoundException(filePath);
        }

        // 파일 크기 확인
        if (file.length() == 0) {
            throw new BackupFileEmptyException(filePath);
        }

        // SQL 파일 검증 (간단)
        try {
            List<String> lines = Files.readLines(Paths.get(filePath));
            if (lines.isEmpty() || !lines.get(0).startsWith("--")) {
                throw new InvalidBackupFileException(filePath);
            }
        } catch (IOException e) {
            throw new BackupException("파일 읽기 실패", e);
        }
    }
}
```

#### ScheduleService

```java
package egovframework.edu.scheduler.service;

@Service
@RequiredArgsConstructor
public class ScheduleService {
    private final ScheduleMapper scheduleMapper;
    private final BackupService backupService;

    /**
     * 백업 스케줄 목록 조회
     */
    public List<ScheduleVO> selectScheduleList() {
        return scheduleMapper.selectScheduleList();
    }

    /**
     * 백업 스케줄 등록
     */
    @Transactional
    public int insertSchedule(ScheduleVO scheduleVO) {
        // 스케줄명 중복 체크
        if (scheduleMapper.selectScheduleNmCount(scheduleVO.getSkllNm()) > 0) {
            throw new DuplicateScheduleNameException(scheduleVO.getSkllNm());
        }

        return scheduleMapper.insertSchedule(scheduleVO);
    }

    /**
     * 스케줄 수정
     */
    public int updateSchedule(ScheduleVO scheduleVO) {
        return scheduleMapper.updateSchedule(scheduleVO);
    }

    /**
     * 스케줄 삭제
     */
    public int deleteSchedule(Long skllId) {
        // 연결된 테이블 먼저 삭제
        scheduleMapper.deleteScheduleTableBySkllId(skllId);

        return scheduleMapper.deleteSchedule(skllId);
    }

    /**
     * 스케줄 테이블 관리
     */
    public void updateScheduleTables(Long skllId, List<String> tableNames) {
        // 기존 테이블 삭제
        scheduleMapper.deleteScheduleTableBySkllId(skllId);

        // 새 테이블 추가
        for (String tableName : tableNames) {
            scheduleMapper.insertScheduleTable(skllId, tableName);
        }
    }
}
```

---

### 2.3 관리자 메인

#### AdminService

```java
package egovframework.edu.admin.service;

@Service
@RequiredArgsConstructor
public class AdminService {
    private final AdminNoticeMapper noticeMapper;
    private final SystemMapper systemMapper;
    private final StatisticsService statisticsService;

    /**
     * 관리자 대시보드 조회
     */
    public DashboardVO selectDashboard() {
        return DashboardVO.builder()
            .pendingApprovalCount(getPendingApprovalCount())
            .recentPostCount(getRecentPostCount())
            .todayVisitorCount(getTodayVisitorCount())
            .visitorChart(getVisitorChartData())
            .build();
    }

    /**
     * 관리 목록 조회
     */
    public List<ManageItemVO> selectManageList() {
        String sysId = SystemContext.getCurrentSystemId();
        List<ManageItemVO> items = new ArrayList<>();

        // 시스템 관리
        if (hasPermission("SYSTEM_MANAGE")) {
            items.addAll(getSystemManageItems());
        }

        // 게시판 관리
        if (hasPermission("BOARD_MANAGE")) {
            items.addAll(getBoardManageItems());
        }

        // 사용자 관리
        if (hasPermission("MEMBER_MANAGE")) {
            items.addAll(getMemberManageItems());
        }

        return items;
    }

    /**
     * 시스템별 로그인
     */
    public LoginResultVO systemLogin(String sysId, String mberId, String password) {
        // 시스템 확인
        SystemVO system = systemMapper.selectSystem(sysId);
        if (system == null || !system.getUseAt().equals("Y")) {
            throw new SystemNotFoundException(sysId);
        }

        // 시스템 컨텍스트 설정
        SystemContext.setCurrentSystemId(sysId);

        // 인증
        return authenticate(mberId, password);
    }

    /**
     * 관리자 공지사항 목록 조회
     */
    public List<AdminNoticeVO> selectNoticeList() {
        return noticeMapper.selectNoticeList();
    }

    /**
     * 공지사항 상세 조회 (조회수 증가)
     */
    public AdminNoticeVO selectNoticeInfo(Long nttId) {
        // 조회수 증가
        noticeMapper.incrementRdcnt(nttId);

        return noticeMapper.selectNotice(nttId);
    }

    /**
     * 관리자 공지사항 등록
     */
    @Transactional
    public int insertNotice(AdminNoticeVO noticeVO) {
        noticeVO.setWrterId(AuthContext.getCurrentMberId());
        noticeVO.setWrterNm(AuthContext.getCurrentMemberNm());
        noticeVO.setCreatDt(LocalDateTime.now());

        return noticeMapper.insertNotice(noticeVO);
    }

    /**
     * 관리자 공지사항 수정
     */
    @Transactional
    public int updateNotice(AdminNoticeVO noticeVO) {
        AdminNoticeVO existing = noticeMapper.selectNotice(noticeVO.getNttId());

        // 작성자 또는 관리자만 수정 가능
        if (!existing.getWrterId().equals(AuthContext.getCurrentMberId())
            && !AuthContext.hasRole("SUPER_ADMIN")) {
            throw new ForbiddenException();
        }

        noticeVO.setUpdtDt(LocalDateTime.now());

        return noticeMapper.updateNotice(noticeVO);
    }

    /**
     * 관리자 공지사항 삭제
     */
    @Transactional
    public int deleteNotice(Long nttId) {
        return noticeMapper.deleteNotice(nttId);
    }
}
```

---

## 3. API 설계

### 3.1 시스템관리 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/system/selectSystemList.do` | - | List<SystemVO> |
| GET | `/api/v1/system/selectSystem.do` | sysId | SystemDetailVO |
| POST | `/api/v1/system/insertSystem.do` | SystemVO | backupId |
| PUT | `/api/v1/system/updateSystem.do` | SystemVO | - |
| DELETE | `/api/v1/system/deleteSystem.do` | sysId | - |
| GET | `/api/v1/system/selectSystemIdDup.do` | sysId | boolean |
| GET | `/api/v1/system/selectSystemInfo.do` | - | SystemInfoVO |
| POST | `/api/v1/system/insertDomain.do` | DomainVO | - |
| PUT | `/api/v1/system/updateDomain.do` | DomainVO | - |
| DELETE | `/api/v1/system/deleteDomain.do` | domainId | - |
| PUT | `/api/v1/system/updateTemplate.do` | templateId | - |

### 3.2 백업관리 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/backup/selectBackupList.do` | - | List<BackupVO> |
| GET | `/api/v1/backup/selectBackupInfo.do` | backupId | BackupVO |
| POST | `/api/v1/backup/totalBackup.do` | backupNm | BackupVO |
| POST | `/api/v1/backup/tableBackup.do` | backupNm, tableNames[] | BackupVO |
| GET | `/api/v1/backup/downloadBackup.do` | backupId | File |
| POST | `/api/v1/backup/totalRestore.do` | backupId, file | RestoreResult |
| POST | `/api/v1/backup/tableRestore.do` | backupId, tableNames[] | RestoreResult |
| GET | `/api/v1/backup/selectScheduleList.do` | - | List<ScheduleVO> |
| POST | `/api/v1/backup/insertSchedule.do` | ScheduleVO | skllId |
| PUT | `/api/v1/backup/updateSchedule.do` | ScheduleVO | - |
| DELETE | `/api/v1/backup/deleteSchedule.do` | skllId | - |
| GET | `/api/v1/backup/selectScheduleTableList.do` | skllId | List<String> |
| POST | `/api/v1/backup/insertScheduleTable.do` | skllId, tableNm | - |

### 3.3 관리자메인 API

| Method | Endpoint | Request | Response |
|--------|----------|---------|----------|
| GET | `/api/v1/admin/loginPage.do` | - | HTML |
| POST | `/api/v1/admin/systemLogin.do` | sysId, mberId, password | LoginResult |
| POST | `/api/v1/admin/login.do` | mberId, password | LoginResult |
| POST | `/api/v1/admin/logout.do` | - | - |
| GET | `/api/v1/admin/selectManageList.do` | - | List<ManageItemVO> |
| GET | `/api/v1/admin/dashboard.do` | - | DashboardVO |
| GET | `/api/v1/admin/selectNoticeList.do` | - | List<AdminNoticeVO> |
| GET | `/api/v1/admin/selectNoticeInfo.do` | nttId | AdminNoticeVO |
| POST | `/api/v1/admin/insertNotice.do` | AdminNoticeVO | nttId |
| PUT | `/api/v1/admin/updateNotice.do` | AdminNoticeVO | - |
| DELETE | `/api/v1/admin/deleteNotice.do` | nttId | - |

---

## 4. 컴포넌트 설계

### 4.1 시스템 관리 UI

```typescript
// frontend/src/pages/admin/system/SystemListPage.tsx
export const SystemListPage: React.FC = () => {
  const { systems, loadSystems, deleteSystem } = useSystemStore();
  const navigate = useNavigate();

  useEffect(() => {
    loadSystems();
  }, []);

  const handleDelete = async (sysId: string) => {
    if (confirm('시스템을 삭제하시겠습니까?')) {
      await deleteSystem(sysId);
    }
  };

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-6">시스템 관리</h1>

      <button
        onClick={() => navigate('/admin/system/insert')}
        className="mb-4 bg-blue-500 text-white px-4 py-2 rounded"
      >
        시스템 등록
      </button>

      <table className="w-full border-collapse">
        <thead>
          <tr className="bg-gray-100">
            <th className="border p-2">시스템 ID</th>
            <th className="border p-2">시스템명</th>
            <th className="border p-2">도메인 수</th>
            <th className="border p-2">상태</th>
            <th className="border p-2">등록일</th>
            <th className="border p-2">관리</th>
          </tr>
        </thead>
        <tbody>
          {systems.map((system) => (
            <tr key={system.sysId}>
              <td className="border p-2">{system.sysId}</td>
              <td className="border p-2">{system.sysNm}</td>
              <td className="border p-2">{system.domainCount}</td>
              <td className="border p-2">
                {system.useAt === 'Y' ? '사용' : '중지'}
              </td>
              <td className="border p-2">{system.creatDt}</td>
              <td className="border p-2">
                <button
                  onClick={() => navigate(`/admin/system/edit/${system.sysId}`)}
                  className="text-blue-500 mr-2"
                >
                  수정
                </button>
                <button
                  onClick={() => handleDelete(system.sysId)}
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

### 4.2 백업 관리 UI

```typescript
// frontend/src/pages/admin/backup/BackupListPage.tsx
export const BackupListPage: React.FC = () => {
  const { backups, loadBackups, totalBackup, tableBackup } = useBackupStore();
  const [selectedTables, setSelectedTables] = useState<string[]>([]);

  const handleTotalBackup = async () => {
    const backupNm = `전체백업_${new Date().toISOString()}`;
    await totalBackup(backupNm);
    alert('백업이 완료되었습니다.');
    loadBackups();
  };

  const handleTableBackup = async () => {
    if (selectedTables.length === 0) {
      alert('백업할 테이블을 선택해주세요.');
      return;
    }
    const backupNm = `테이블백업_${new Date().toISOString()}`;
    await tableBackup(backupNm, selectedTables);
    alert('백업이 완료되었습니다.');
    loadBackups();
  };

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-6">백업 관리</h1>

      {/* 백업 버튼 */}
      <div className="mb-6 flex gap-4">
        <button
          onClick={handleTotalBackup}
          className="bg-blue-500 text-white px-4 py-2 rounded"
        >
          전체 백업
        </button>
        <button
          onClick={handleTableBackup}
          className="bg-green-500 text-white px-4 py-2 rounded"
        >
          테이블 백업
        </button>
      </div>

      {/* 테이블 선택 */}
      <div className="mb-4">
        <h3 className="font-semibold mb-2">백업 대상 테이블</h3>
        <div className="grid grid-cols-4 gap-2">
          {availableTables.map((table) => (
            <label key={table} className="flex items-center">
              <input
                type="checkbox"
                value={selectedTables.includes(table)}
                onChange={(e) => {
                  if (e.target.checked) {
                    setSelectedTables([...selectedTables, table]);
                  } else {
                    setSelectedTables(selectedTables.filter(t => t !== table));
                  }
                }}
                className="mr-2"
              />
              {table}
            </label>
          ))}
        </div>
      </div>

      {/* 백업 목록 테이블 */}
      <table className="w-full border-collapse">
        <thead>
          <tr className="bg-gray-100">
            <th className="border p-2">백업명</th>
            <th className="border p-2">유형</th>
            <th className="border p-2">크기</th>
            <th className="border p-2">백업일</th>
            <th class="border p-2">관리</th>
          </tr>
        </thead>
        <tbody>
          {backups.map((backup) => (
            <tr key={backup.backupId}>
              <td className="border p-2">{backup.backupNm}</td>
              <td className="border p-2">
                {backup.backupTy === 'total' ? '전체' : '테이블'}
              </td>
              <td className="border p-2">
                {formatFileSize(backup.fileSize)}
              </td>
              <td className="border p-2">{backup.backupDt}</td>
              <td className="border p-2">
                <button className="text-blue-500 mr-2">다운로드</button>
                <button className="text-green-500 mr-2">복원</button>
                <button className="text-red-500">삭제</button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
```

### 4.3 대시보드 UI

```typescript
// frontend/src/pages/admin/dashboard/DashboardPage.tsx
export const DashboardPage: React.FC = () => {
  const { dashboard, loadDashboard } = useDashboardStore();

  useEffect(() => {
    loadDashboard();
  }, []);

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-6">관리자 대시보드</h1>

      {/* 요약 카드 */}
      <div className="grid grid-cols-4 gap-4 mb-6">
        <div className="bg-blue-500 text-white p-6 rounded">
          <div className="text-sm">승인 대기 회원</div>
          <div className="text-3xl font-bold mt-2">
            {dashboard.pendingApprovalCount}
          </div>
        </div>
        <div className="bg-green-500 text-white p-6 rounded">
          <div className="text-sm">최근 게시글 수</div>
          <div className="text-3xl font-bold mt-2">
            {dashboard.recentPostCount}
          </div>
        </div>
        <div className="bg-purple-500 text-white p-6 rounded">
          <div className="text-sm">오늘 방문자</div>
          <div className="text-3xl font-bold mt-2">
            {dashboard.todayVisitorCount}
          </div>
        </div>
        <div className="bg-orange-500 text-white p-6 rounded">
          <div className="text-sm">총 회원수</div>
          <div className="text-3xl font-bold mt-2">
            {dashboard.totalMemberCount}
          </div>
        </div>
      </div>

      {/* 차트 영역 */}
      <div className="grid grid-cols-2 gap-6">
        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">방문자 추이</h2>
          <VisitorChart data={dashboard.visitorChart} />
        </div>

        <div className="border rounded p-4">
          <h2 className="text-lg font-bold mb-4">승인 대기 추이</h2>
          <ApprovalChart data={dashboard.approvalChart} />
        </div>
      </div>
    </div>
  );
};
```

---

## 5. 스케줄러 설계

### 5.1 백업 스케줄 실행

```java
@Component
@RequiredArgsConstructor
public class BackupScheduler {
    private final ScheduleService scheduleService;
    private final BackupService backupService;

    /**
     * 스케줄에 따른 백업 실행
     * 매일 02:00, 12:00, 22:00 실행
     */
    @Scheduled(cron = "0 0 2,12,22 * * ?")
    public void executeScheduledBackups() {
        try {
            List<ScheduleVO> schedules = scheduleService.selectActiveSchedules();

            for (ScheduleVO schedule : schedules) {
                try {
                    // 스케줄 테이블 목록 조회
                    List<String> tableNames = scheduleService.selectScheduleTables(schedule.getSkllId());

                    // 테이블별 백업
                    if (tableNames.isEmpty()) {
                        // 전체 백업
                        backupService.tableBackup(
                            schedule.getSkllNm(),
                            Arrays.asList("*")
                        );
                    } else {
                        // 선택 테이블 백업
                        backupService.tableBackup(
                            schedule.getSkllNm(),
                            tableNames
                        );
                    }

                    // 마지막 실행일시 갱신
                    scheduleService.updateLastExecDt(schedule.getSkllId());

                } catch (Exception e) {
                    log.error("백업 스케줄 실행 실패: {}", schedule.getSkllNm(), e);
                }
            }
        } catch (Exception e) {
            log.error("백업 스케줄 실행 실패", e);
        }
    }
}
```

---

## 6. 상태 설계

### 6.1 시스템 컨텍스트

```java
@Component
public class SystemContext {
    private static final ThreadLocal<String> CURRENT_SYSTEM = new ThreadLocal<>();

    public static void setCurrentSystemId(String sysId) {
        CURRENT_SYSTEM.set(sysId);
    }

    public static String getCurrentSystemId() {
        String sysId = CURRENT_SYSTEM.get();
        if (sysId == null) {
            throw new SystemContextNotSetException();
        }
        return sysId;
    }

    public static void clear() {
        CURRENT_SYSTEM.remove();
    }
}
```

---

## 7. 데이터베이스 설계

### 7.1 테이블 ERD

```
COMTN_SYSTEM (시스템)
├── SYS_ID (PK)
├── SYS_NM
├── SYS_DC
├── TMPLAT_ID
└── USE_AT

COMTN_SYSTEM_DOMAIN (시스템 도메인)
├── DOMAIN_ID (PK)
├── SYS_ID (FK → COMTN_SYSTEM)
├── DOMAIN_NM
├── DOMAIN_URL
├── SSL_YN
└── MAIN_YN

COMTN_BACKUP (백업)
├── BACKUP_ID (PK)
├── BACKUP_NM
├── BACKUP_TY
├── FILE_PATH
├── FILE_SIZE
├── TABLE_LIST
├── BACKUP_DT
└── SYS_ID

COMTN_BACKUP_SCHEDULE (백업 스케줄)
├── SKLL_ID (PK)
├── SKLL_NM
├── CRON_EXPR
├── USE_YN
└── LAST_EXEC_DT

COMTN_BACKUP_SCHEDULE_TABLE (스케줄 테이블)
├── SKLL_ID (FK)
└── TABLE_NM

COMTN_ADMIN_NOTICE (관리자 공지사항)
├── NTT_ID (PK)
├── NTT_SJ
├── NTT_CN
├── WRTER_ID
├── WRTER_NM
├── RDCNT
├── NOTICE_BEGIN_DE
├── NOTICE_END_DE
├── ATCH_FILE_ID
└── CREAT_DT
```

---

## 8. 보안 설계

### 8.1 시스템 분리

```java
@Service
public class SystemInterceptor implements HandlerInterceptor {
    @Override
    public boolean preHandle(HttpServletRequest request, HttpServletResponse response, Object handler) {
        String sysId = extractSystemId(request);

        if (sysId != null) {
            // 시스템 존재 확인
            SystemVO system = systemService.selectSystem(sysId);
            if (system == null || !system.getUseAt().equals("Y")) {
                throw new SystemNotFoundException(sysId);
            }

            // 시스템 컨텍스트 설정
            SystemContext.setCurrentSystemId(sysId);
        }

        return true;
    }

    @Override
    public void afterCompletion(HttpServletRequest request, HttpServletResponse response, Object handler) {
        SystemContext.clear();
    }
}
```

### 8.2 백업 파일 암호화

```java
@Component
public class BackupEncryptor {
    private final String secretKey;

    @PostConstruct
    public void init() {
        // 환경변수에서 암호화 키 로드
        secretKey = environment.getProperty("backup.encrypt.key");
    }

    public String encryptBackupFile(String filePath) {
        // 백업 파일 암호화
        // ...
    }
}
```

---

## 9. 의존성 그래프

### 9.1 시스템 아키텍처

```mermaid
graph TB
    subgraph Frontend
        SystemManagement[SystemManagement.tsx]
        BackupManagement[BackupManagement.tsx]
        ScheduleList[ScheduleList.tsx]
        Dashboard[Dashboard.tsx]
        NoticeList[NoticeList.tsx]
    end

    subgraph Backend
        SystemService[SystemService]
        BackupService[BackupService]
        ScheduleService[ScheduleService]
        AdminService[AdminService]
        DataInitService[DataInitService]
    end

    subgraph DataLayer
        SystemMapper[SystemMapper]
        DomainMapper[DomainMapper]
        BackupMapper[BackupMapper]
        AdminMapper[AdminMapper]
    end

    subgraph External
        PgDumpWrapper[pg_dump]
        PgRestoreWrapper[pg_restore]
        FileStorage[File System/S3]
    end

    subgraph Database
        COMTN_SYSTEM[(COMTN_SYSTEM)]
        COMTN_DOMAIN[(COMTN_DOMAIN)]
        COMTN_BACKUP[(COMTN_BACKUP)]
        COMTN_BACKUP_SCHEDULE[(COMTN_BACKUP_SCHEDULE)]
    end

    Frontend -->|REST API| Backend
    Backend -->|MyBatis| DataLayer
    DataLayer -->|JDBC| Database
    BackupService -->|Process| PgDumpWrapper
    BackupService -->|Storage| FileStorage
```

### 9.2 서비스 간 의존성

```mermaid
graph LR
    A[SystemService] --> B[DataInitService]
    A --> C[DomainMapper]
    D[BackupService] --> E[FileStorageService]
    D --> F[Encryptor]
    D --> G[PgDumpWrapper]
    D --> H[PgRestoreWrapper]
    I[ScheduleService] --> D
    J[AdminService] --> K[AdminMapper]
```

