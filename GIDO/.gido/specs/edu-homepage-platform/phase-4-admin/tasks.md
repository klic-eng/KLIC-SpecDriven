# Phase 4: 관리/운영 시스템 - 구현 작업

---
spec_id: "edu-homepage-platform/phase-4-admin"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"
phase: "tasks"
---

## 1. 작업 목록

### Week 1: 시스템 관리 + 백업 기초

| ID | 작업 | 상세 | 우선순위 | 의존 |
|----|------|------|----------|------|
| T4-001 | 시스템 테이블 생성 | COMTN_SYSTEM, COMTN_DOMAIN DDL | P1 | - |
| T4-002 | SystemMapper 구현 | MyBatis 매퍼 | P1 | T4-001 |
| T4-003 | DomainMapper 구현 | MyBatis 매퍼 | P1 | T4-001 |
| T4-004 | SystemService 구현 | CRUD, 도메인 관리 | P1 | T4-002, T4-003 |
| T4-005 | DataInitService 구현 | 초기 데이터 생성 | P1 | T4-002 |
| T4-006 | 시스템 관리 API 컨트롤러 | REST API | P1 | T4-004 |
| T4-007 | 백업 테이블 생성 | COMTN_BACKUP, COMTN_BACKUP_SCHEDULE | P1 | - |
| T4-008 | BackupMapper 구현 | MyBatis 매퍼 | P1 | T4-007 |
| T4-009 | BackupService 구현 | 백업/복원 로직 | P1 | T4-008 |
| T4-010 | FileStorageService 구현 | 파일 저장/로드 | P1 | T4-007 |
| T4-011 | 백업 관리 API 컨트롤러 | REST API | P1 | T4-009 |
| T4-012 | React 시스템 관리 UI | 리스트, 폼 | P1 | T4-006 |
| T4-013 | React 백업 관리 UI | 리스트, 백업 실행 | P1 | T4-011 |
| T4-014 | pg_dump 래퍼 구현 | PostgreSQL 백업 | P1 | T4-009 |
| T4-015 | pg_restore 래퍼 구현 | PostgreSQL 복원 | P1 | T4-009 |

### Week 2: 스케줄링 + 관리자 메인

| ID | 작업 | 상세 | 우선순위 | 의존 |
|----|------|------|----------|------|
| T4-101 | ScheduleService 구현 | 스케줄 관리 | P1 | T4-008 |
| T4-102 | 백업 스케줄러 구현 | Spring Scheduler | P1 | T4-101 |
| T4-103 | 스케줄 테이블 관리 API | REST API | P1 | T4-101 |
| T4-104 | 관리자 공지사항 테이블 | COMTN_ADMIN_NOTICE DDL | P1 | - |
| T4-105 | AdminMapper 구현 | MyBatis 매퍼 | P1 | T4-104 |
| T4-106 | AdminService 구현 | 공지사항 CRUD | P1 | T4-105 |
| T4-107 | 관리자 API 컨트롤러 | REST API | P1 | T4-106 |
| T4-108 | React 스케줄 관리 UI | 리스트, Cron 표현식 에디터 | P1 | T4-103 |
| T4-109 | React 관리자 메인 UI | 로그인, 대시보드 | P1 | T4-107 |
| T4-110 | React 공지사항 UI | 리스트, 폼 | P1 | T4-107 |
| T4-111 | 대시보드 차트 구현 | Recharts | P1 | T4-109 |
| T4-112 | 시스템별 로그인 구현 | Multi-tenant 인증 | P1 | T4-004 |
| T4-113 | 백업 파일 암호화 | AES-256 | P2 | T4-009 |
| T4-114 | 복원 파일 검증 | 체크섬, 무결성 | P2 | T4-009 |
| T4-115 | 백업 알림 구현 | 이메일/슬랙 | P2 | T4-102 |

---

## 2. 작업 상세

### T4-001: 시스템 테이블 생성

```sql
-- migration/V4__create_system_tables.sql
CREATE TABLE COMTN_SYSTEM (
    SYS_ID          VARCHAR(20)     PRIMARY KEY,
    SYS_NM          VARCHAR(100)    NOT NULL,
    SYS_DC          VARCHAR(500),
    TMPLAT_ID       VARCHAR(20)     NOT NULL,
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

CREATE TABLE COMTN_DOMAIN (
    DOMAIN_ID       BIGSERIAL       PRIMARY KEY,
    SYS_ID          VARCHAR(20)     NOT NULL,
    DOMAIN_NM       VARCHAR(100)    NOT NULL,
    DOMAIN_URL      VARCHAR(200)    NOT NULL,
    IS_MAIN         CHAR(1)         NOT NULL DEFAULT 'N',
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,
    CONSTRAINT FK_DOMAIN_SYSTEM FOREIGN KEY (SYS_ID) REFERENCES COMTN_SYSTEM(SYS_ID)
);

CREATE INDEX IDX_SYSTEM_USE ON COMTN_SYSTEM(USE_AT);
CREATE INDEX IDX_DOMAIN_SYS ON COMTN_DOMAIN(SYS_ID);
CREATE INDEX IDX_DOMAIN_USE ON COMTN_DOMAIN(USE_AT);

COMMENT ON TABLE COMTN_SYSTEM IS '시스템(멀티사이트) 테이블';
COMMENT ON COLUMN COMTN_SYSTEM.SYS_ID IS '시스템 ID';
COMMENT ON COLUMN COMTN_SYSTEM.SYS_NM IS '시스템명';
COMMENT ON COLUMN COMTN_SYSTEM.TMPLAT_ID IS '템플릿 ID';

COMMENT ON TABLE COMTN_DOMAIN IS '도메인 테이블';
COMMENT ON COLUMN COMTN_DOMAIN.DOMAIN_ID IS '도메인 ID';
COMMENT ON COLUMN COMTN_DOMAIN.SYS_ID IS '시스템 ID';
COMMENT ON COLUMN COMTN_DOMAIN.IS_MAIN IS '대표 도메인 여부';
```

**인수 조건**:
- [ ] 테이블 생성 성공
- [ ] 외래키 제약조건 생성
- [ ] 인덱스 생성 성공
- [ ] 코멘트 추가 완료

---

### T4-002: SystemMapper 구현

**파일**: `src/main/java/egovframework/edu/system/mapper/SystemMapper.java`

```java
package egovframework.edu.system.mapper;

import org.apache.ibatis.annotations.Mapper;
import org.apache.ibatis.annotations.Param;
import egovframework.edu.system.vo.SystemVO;
import java.util.List;

@Mapper
public interface SystemMapper {
    /**
     * 시스템 목록 조회
     */
    List<SystemVO> selectSystemList(SystemVO systemVO);

    /**
     * 시스템 상세 조회
     */
    SystemVO selectSystem(@Param("sysId") String sysId);

    /**
     * 시스템 ID 중복 체크
     */
    int selectSystemIdCount(@Param("sysId") String sysId);

    /**
     * 시스템 등록
     */
    int insertSystem(SystemVO systemVO);

    /**
     * 시스템 수정
     */
    int updateSystem(SystemVO systemVO);

    /**
     * 시스템 삭제
     */
    int deleteSystem(@Param("sysId") String sysId);

    /**
     * 시스템 관련 데이터 카운트
     */
    long countSystemData(@Param("sysId") String sysId);
}
```

**파일**: `src/main/resources/mapper/system/SystemMapper.xml`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE mapper PUBLIC "-//mybatis.org//DTD Mapper 3.0//EN"
    "http://mybatis.org/dtd/mybatis-3-mapper.dtd">
<mapper namespace="egovframework.edu.system.mapper.SystemMapper">

    <sql id="systemSelectList">
        SELECT  SYS_ID,
                SYS_NM,
                SYS_DC,
                TMPLAT_ID,
                USE_AT,
                FRST_REGIST_DT,
                LAST_UPDT_DT
        FROM    COMTN_SYSTEM
    </sql>

    <select id="selectSystemList" resultType="egovframework.edu.system.vo.SystemVO">
        <include refid="systemSelectList" />
        <where>
            <if test="searchType == 'sysNm' and keyword != null and keyword != ''">
                AND SYS_NM LIKE CONCAT('%', #{keyword}, '%')
            </if>
            <if test="searchType == 'useAt' and keyword != null and keyword != ''">
                AND USE_AT = #{keyword}
            </if>
        </where>
        ORDER BY FRST_REGIST_DT DESC
    </select>

    <select id="selectSystem" resultType="egovframework.edu.system.vo.SystemVO">
        <include refid="systemSelectList" />
        WHERE SYS_ID = #{sysId}
    </select>

    <select id="selectSystemIdCount" resultType="int">
        SELECT COUNT(*) FROM COMTN_SYSTEM
        WHERE SYS_ID = #{sysId}
    </select>

    <insert id="insertSystem" parameterType="egovframework.edu.system.vo.SystemVO">
        INSERT INTO COMTN_SYSTEM (
            SYS_ID, SYS_NM, SYS_DC, TMPLAT_ID, USE_AT
        ) VALUES (
            #{sysId}, #{sysNm}, #{sysDc}, #{tmplatId}, #{useAt}
        )
    </insert>

    <update id="updateSystem" parameterType="egovframework.edu.system.vo.SystemVO">
        UPDATE COMTN_SYSTEM
        SET  SYS_NM = #{sysNm},
             SYS_DC = #{sysDc},
             TMPLAT_ID = #{tmplatId},
             USE_AT = #{useAt},
             LAST_UPDT_DT = CURRENT_TIMESTAMP
        WHERE SYS_ID = #{sysId}
    </update>

    <delete id="deleteSystem">
        DELETE FROM COMTN_SYSTEM
        WHERE SYS_ID = #{sysId}
    </delete>

</mapper>
```

**인수 조건**:
- [ ] selectSystemList: 검색 조건 동작
- [ ] selectSystemIdCount: 중복 체크 동작
- [ ] 단위 테스트 통과

---

### T4-004: SystemService 구현

**파일**: `src/main/java/egovframework/edu/system/service/SystemService.java`

```java
package egovframework.edu.system.service;

import egovframework.edu.system.mapper.SystemMapper;
import egovframework.edu.system.mapper.DomainMapper;
import egovframework.edu.system.service.DataInitService;
import egovframework.edu.system.vo.SystemVO;
import egovframework.edu.system.vo.SystemDetailVO;
import egovframework.edu.system.exception.DuplicateSystemIdException;
import egovframework.edu.system.exception.HasDataException;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;
import org.springframework.context.annotation.Lazy;

import java.util.List;

@Service
@RequiredArgsConstructor
@Transactional
public class SystemService {

    private final SystemMapper systemMapper;
    private final DomainMapper domainMapper;
    @Lazy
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
        if (system == null) {
            throw new SystemNotFoundException(sysId);
        }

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

        // 초기 데이터 생성 (비동기)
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
    public SystemVO selectSystemInfo() {
        String sysId = SystemContext.getCurrentSystemId();
        return systemMapper.selectSystem(sysId);
    }
}
```

**인수 조건**:
- [ ] insertSystem: 중복 ID 예외 발생
- [ ] insertSystem: 초기 데이터 생성 호출
- [ ] deleteSystem: 관련 데이터 있으면 예외 발생
- [ ] 단위 테스트 커버리지 80% 이상

---

### T4-007: 백업 테이블 생성

```sql
-- migration/V4__create_backup_tables.sql
CREATE TABLE COMTN_BACKUP (
    BACKUP_ID       BIGSERIAL       PRIMARY KEY,
    BACKUP_NM       VARCHAR(100)    NOT NULL,
    BACKUP_TY       VARCHAR(20)     NOT NULL,  -- total, table
    FILE_PATH       VARCHAR(500)    NOT NULL,
    FILE_SIZE       BIGINT,
    TABLE_LIST      TEXT,           -- JSON array for table backup
    BACKUP_DT       TIMESTAMP       NOT NULL,
    SYS_ID          VARCHAR(20)     NOT NULL,
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECKSUM        VARCHAR(64)
);

CREATE TABLE COMTN_BACKUP_SCHEDULE (
    SCHEDULE_ID     BIGSERIAL       PRIMARY KEY,
    SCHEDULE_NM     VARCHAR(100)    NOT NULL,
    CRON_EXPR       VARCHAR(100)    NOT NULL,
    BACKUP_TY       VARCHAR(20)     NOT NULL,
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,
    SYS_ID          VARCHAR(20)     NOT NULL
);

CREATE TABLE COMTN_BACKUP_SCHEDULE_TABLE (
    SCHEDULE_TABLE_ID   BIGSERIAL   PRIMARY KEY,
    SCHEDULE_ID         BIGINT      NOT NULL,
    TABLE_NM            VARCHAR(50) NOT NULL,
    CONSTRAINT FK_SCHEDULE_TABLE FOREIGN KEY (SCHEDULE_ID)
        REFERENCES COMTN_BACKUP_SCHEDULE(SCHEDULE_ID) ON DELETE CASCADE
);

CREATE TABLE COMTN_RESTORE_HISTORY (
    RESTORE_ID      BIGSERIAL       PRIMARY KEY,
    BACKUP_ID       BIGINT          NOT NULL,
    RESTORE_TY      VARCHAR(20)     NOT NULL,
    RESULT          VARCHAR(20)     NOT NULL,
    ERROR_MSG       TEXT,
    RESTORE_DT      TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    RESTORE_USER_ID VARCHAR(20)     NOT NULL
);

CREATE INDEX IDX_BACKUP_SYS ON COMTN_BACKUP(SYS_ID);
CREATE INDEX IDX_BACKUP_DT ON COMTN_BACKUP(BACKUP_DT);
CREATE INDEX IDX_SCHEDULE_USE ON COMTN_BACKUP_SCHEDULE(USE_AT);

COMMENT ON TABLE COMTN_BACKUP IS '백업 정보 테이블';
COMMENT ON TABLE COMTN_BACKUP_SCHEDULE IS '백업 스케줄 테이블';
COMMENT ON TABLE COMTN_BACKUP_SCHEDULE_TABLE IS '백업 스케줄 테이블 목록';
COMMENT ON TABLE COMTN_RESTORE_HISTORY IS '복원 이력 테이블';
```

**인수 조건**:
- [ ] 테이블 생성 성공
- [ ] 외래키 제약조건 생성
- [ ] 인덱스 생성 성공
- [ ] 코멘트 추가 완료

---

### T4-009: BackupService 구현

**파일**: `src/main/java/egovframework/edu/backup/service/BackupService.java`

```java
package egovframework.edu.backup.service;

import egovframework.edu.backup.mapper.BackupMapper;
import egovframework.edu.backup.service.FileStorageService;
import egovframework.edu.backup.service.Encryptor;
import egovframework.edu.backup.vo.BackupVO;
import egovframework.edu.backup.vo.RestoreResult;
import egovframework.edu.backup.vo.BackupExecutionResult;
import egovframework.edu.common.util.SystemContext;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;
import org.springframework.web.multipart.MultipartFile;

import java.io.File;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.List;

@Slf4j
@Service
@RequiredArgsConstructor
public class BackupService {

    private final BackupMapper backupMapper;
    private final FileStorageService fileStorageService;
    private final Encryptor encryptor;
    private final PgDumpWrapper pgDumpWrapper;
    private final PgRestoreWrapper pgRestoreWrapper;

    /**
     * 전체 백업
     */
    @Transactional
    public BackupVO totalBackup(String backupNm) {
        String backupId = generateBackupId();
        String fileName = backupId + ".sql";
        String filePath = String.format("/backup/%s/%s",
            LocalDate.now().format(DateTimeFormatter.ofPattern("yyyyMM")), fileName);

        try {
            // 백업 실행
            BackupExecutionResult result = pgDumpWrapper.executeTotalDump(filePath);

            // 체크섬 계산
            String checksum = calculateChecksum(filePath);

            // 백업 정보 저장
            BackupVO backupVO = BackupVO.builder()
                .backupId(Long.parseLong(backupId))
                .backupNm(backupNm)
                .backupTy("total")
                .filePath(filePath)
                .fileSize(result.getFileSize())
                .backupDt(LocalDateTime.now())
                .sysId(SystemContext.getCurrentSystemId())
                .checksum(checksum)
                .build();

            backupMapper.insertBackup(backupVO);

            log.info("전체 백업 완료: {}", filePath);
            return backupVO;

        } catch (Exception e) {
            log.error("백업 실패", e);
            throw new BackupException("백업 실패: " + e.getMessage(), e);
        }
    }

    /**
     * 테이블별 백업
     */
    @Transactional
    public BackupVO tableBackup(String backupNm, List<String> tableNames) {
        String backupId = generateBackupId();
        String fileName = backupId + ".sql";
        String filePath = String.format("/backup/%s/%s",
            LocalDate.now().format(DateTimeFormatter.ofPattern("yyyyMM")), fileName);

        try {
            // 백업 실행
            BackupExecutionResult result = pgDumpWrapper.executeTableDump(filePath, tableNames);

            // 체크섬 계산
            String checksum = calculateChecksum(filePath);

            // JSON으로 테이블 목록 저장
            String tableListJson = new Gson().toJson(tableNames);

            BackupVO backupVO = BackupVO.builder()
                .backupId(Long.parseLong(backupId))
                .backupNm(backupNm)
                .backupTy("table")
                .filePath(filePath)
                .fileSize(result.getFileSize())
                .tableList(tableListJson)
                .backupDt(LocalDateTime.now())
                .sysId(SystemContext.getCurrentSystemId())
                .checksum(checksum)
                .build();

            backupMapper.insertBackup(backupVO);

            log.info("테이블 백업 완료: {}", filePath);
            return backupVO;

        } catch (Exception e) {
            log.error("백업 실패", e);
            throw new BackupException("백업 실패: " + e.getMessage(), e);
        }
    }

    /**
     * 전체 복원
     */
    @Transactional
    public RestoreResult totalRestore(Long backupId, MultipartFile backupFile) {
        try {
            // 백업 정보 조회
            BackupVO backup = backupMapper.selectBackup(backupId);

            // 파일 업로드
            String filePath = fileStorageService.uploadBackupFile(backupFile);

            // 파일 검증
            validateBackupFile(filePath, backup.getChecksum());

            // 복원 실행
            RestoreResult result = pgRestoreWrapper.executeRestore(filePath);

            // 복원 이력 기록
            backupMapper.insertRestoreHistory(RestoreHistoryVO.builder()
                .backupId(backupId)
                .restoreTy("total")
                .result(result.isSuccess() ? "SUCCESS" : "FAIL")
                .errorMsg(result.getErrorMsg())
                .restoreUserId(SecurityContext.getCurrentUserId())
                .build());

            log.info("전체 복원 완료: {}", filePath);
            return result;

        } catch (Exception e) {
            log.error("복원 실패", e);
            throw new RestoreException("복원 실패: " + e.getMessage(), e);
        }
    }

    /**
     * 백업 목록 조회
     */
    public List<BackupVO> selectBackupList(BackupVO backupVO) {
        return backupMapper.selectBackupList(backupVO);
    }

    /**
     * 백업 상세 조회
     */
    public BackupVO selectBackup(Long backupId) {
        return backupMapper.selectBackup(backupId);
    }

    /**
     * 백업 ID 생성
     */
    private String generateBackupId() {
        String dateStr = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMddHHmmss"));
        return dateStr;
    }

    /**
     * 체크섬 계산
     */
    private String calculateChecksum(String filePath) throws Exception {
        return encryptor.calculateSHA256(filePath);
    }

    /**
     * 백업 파일 검증
     */
    private void validateBackupFile(String filePath, String expectedChecksum) {
        String actualChecksum = encryptor.calculateSHA256(filePath);

        if (!actualChecksum.equals(expectedChecksum)) {
            throw new BackupValidationException("체크섬 불일치");
        }

        File file = new File(filePath);
        if (!file.exists() || file.length() == 0) {
            throw new BackupValidationException("백업 파일이 비어있습니다");
        }
    }
}
```

**인수 조건**:
- [ ] totalBackup: pg_dump 실행 성공
- [ ] totalBackup: 체크섬 계산
- [ ] totalRestore: 파일 검증 동작
- [ ] 단위 테스트 커버리지 80% 이상

---

### T4-014: pg_dump 래퍼 구현

**파일**: `src/main/java/egovframework/edu/backup/service/PgDumpWrapper.java`

```java
package egovframework.edu.backup.service;

import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.List;

@Slf4j
@Component
@RequiredArgsConstructor
public class PgDumpWrapper {

    @Value("${spring.datasource.url}")
    private String dbUrl;

    @Value("${spring.datasource.username}")
    private String dbUser;

    @Value("${backup.storage.path:/backup}")
    private String backupStoragePath;

    @Value("${backup.pg_dump.path:pg_dump}")
    private String pgDumpPath;

    /**
     * 전체 백업 실행
     */
    public BackupExecutionResult executeTotalDump(String outputPath) {
        try {
            // 디렉토리 생성
            Path path = Paths.get(outputPath);
            Files.createDirectories(path.getParent());

            // pg_dump 명령 구성
            List<String> command = List.of(
                pgDumpPath,
                "--host=" + extractHost(dbUrl),
                "--port=" + extractPort(dbUrl),
                "--username=" + dbUser,
                "--dbname=" + extractDbName(dbUrl),
                "--no-owner",
                "--no-acl",
                "--file=" + outputPath
            );

            log.info("pg_dump 명령: {}", String.join(" ", command));

            // 환경 변수 설정 (PGPASSWORD)
            ProcessBuilder pb = new ProcessBuilder(command);
            pb.environment().put("PGPASSWORD", extractPassword());

            Process process = pb.start();

            // 출력 스트림 읽기
            BufferedReader reader = new BufferedReader(
                new InputStreamReader(process.getErrorStream()));

            String line;
            StringBuilder output = new StringBuilder();
            while ((line = reader.readLine()) != null) {
                output.append(line).append("\n");
            }

            int exitCode = process.waitFor();

            if (exitCode != 0) {
                throw new BackupException("pg_dump 실패: " + output);
            }

            // 파일 크기 확인
            File file = new File(outputPath);
            long fileSize = file.length();

            log.info("백업 완료: {}, 크기: {} bytes", outputPath, fileSize);

            return BackupExecutionResult.builder()
                .success(true)
                .filePath(outputPath)
                .fileSize(fileSize)
                .build();

        } catch (Exception e) {
            log.error("백업 실패", e);
            throw new BackupException("백업 실행 실패", e);
        }
    }

    /**
     * 테이블별 백업 실행
     */
    public BackupExecutionResult executeTableDump(String outputPath, List<String> tableNames) {
        try {
            Path path = Paths.get(outputPath);
            Files.createDirectories(path.getParent());

            // 테이블 목록 구성
            String tableList = String.join(" ", tableNames);

            List<String> command = List.of(
                pgDumpPath,
                "--host=" + extractHost(dbUrl),
                "--port=" + extractPort(dbUrl),
                "--username=" + dbUser,
                "--dbname=" + extractDbName(dbUrl),
                "--no-owner",
                "--no-acl",
                "-t", tableList,
                "--file=" + outputPath
            );

            log.info("pg_dump 명령 (테이블): {}", String.join(" ", command));

            ProcessBuilder pb = new ProcessBuilder(command);
            pb.environment().put("PGPASSWORD", extractPassword());

            Process process = pb.start();
            int exitCode = process.waitFor();

            if (exitCode != 0) {
                throw new BackupException("pg_dump 실패");
            }

            File file = new File(outputPath);

            return BackupExecutionResult.builder()
                .success(true)
                .filePath(outputPath)
                .fileSize(file.length())
                .build();

        } catch (Exception e) {
            log.error("백업 실패", e);
            throw new BackupException("백업 실행 실패", e);
        }
    }

    /**
     * DB URL에서 호스트 추출
     */
    private String extractHost(String url) {
        // jdbc:postgresql://localhost:5432/dbname
        String[] parts = url.split("//")[1].split(":");
        return parts[0];
    }

    /**
     * DB URL에서 포트 추출
     */
    private String extractPort(String url) {
        String[] parts = url.split("//")[1].split(":")[1].split("/");
        return parts[0];
    }

    /**
     * DB URL에서 데이터베이스명 추출
     */
    private String extractDbName(String url) {
        return url.split("/")[url.split("/").length - 1];
    }

    /**
     * DB 비밀번호 추출 (환경변수 또는 설정)
     */
    private String extractPassword() {
        // 실제로는 환경변수 또는 별도 설정에서 가져와야 함
        return System.getenv("DB_PASSWORD");
    }
}
```

**인수 조건**:
- [ ] executeTotalDump: pg_dump 실행 성공
- [ ] executeTableDump: 테이블 필터링 동작
- [ ] 단위 테스트 통과

---

### T4-102: 백업 스케줄러 구현

**파일**: `src/main/java/egovframework/edu/scheduler/service/BackupScheduler.java`

```java
package egovframework.edu.scheduler.service;

import egovframework.edu.backup.mapper.BackupMapper;
import egovframework.edu.backup.mapper.ScheduleMapper;
import egovframework.edu.backup.service.BackupService;
import egovframework.edu.backup.vo.ScheduleVO;
import egovframework.edu.backup.vo.BackupVO;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Component;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Component
@RequiredArgsConstructor
public class BackupScheduler {

    private final ScheduleMapper scheduleMapper;
    private final BackupService backupService;

    /**
     * 매분 실행되는 스케줄 체크
     */
    @Scheduled(cron = "0 * * * * *")
    public void checkAndExecuteSchedules() {
        List<ScheduleVO> schedules = scheduleMapper.selectActiveSchedules(LocalDateTime.now());

        for (ScheduleVO schedule : schedules) {
            try {
                executeBackupSchedule(schedule);
            } catch (Exception e) {
                log.error("스케줄 실행 실패: {}", schedule.getScheduleNm(), e);
            }
        }
    }

    /**
     * 백업 스케줄 실행
     */
    private void executeBackupSchedule(ScheduleVO schedule) {
        log.info("백업 스케줄 실행: {}", schedule.getScheduleNm());

        BackupVO backup;
        String backupNm = String.format("[자동] %s %s",
            schedule.getScheduleNm(),
            LocalDateTime.now().format(java.time.format.DateTimeFormatter.ofPattern("yyyyMMdd HHmmss")));

        if ("total".equals(schedule.getBackupTy())) {
            backup = backupService.totalBackup(backupNm);
        } else {
            List<String> tableNames = scheduleMapper.selectScheduleTables(schedule.getScheduleId());
            backup = backupService.tableBackup(backupNm, tableNames);
        }

        log.info("백업 완료: ID={}, 경로={}", backup.getBackupId(), backup.getFilePath());

        // 마지막 실행일시 업데이트
        scheduleMapper.updateLastExecutedDt(schedule.getScheduleId(), LocalDateTime.now());
    }
}
```

**인수 조건**:
- [ ] 스케줄러가 정기적으로 실행
- [ ] 활성화된 스케줄만 실행
- [ ] 백업 완료 후 실행일시 업데이트

---

### T4-112: 시스템별 로그인 구현

**파일**: `src/main/java/egovframework/edu/system/filter/SystemContextFilter.java`

```java
package egovframework.edu.system.filter;

import egovframework.edu.system.util.SystemContext;
import egovframework.edu.system.util.DomainResolver;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Component;
import org.springframework.web.filter.OncePerRequestFilter;

import javax.servlet.FilterChain;
import javax.servlet.ServletException;
import javax.servlet.http.HttpServletRequest;
import javax.servlet.http.HttpServletResponse;
import java.io.IOException;

@Slf4j
@Component
@RequiredArgsConstructor
public class SystemContextFilter extends OncePerRequestFilter {

    private final DomainResolver domainResolver;

    @Override
    protected void doFilterInternal(
        HttpServletRequest request,
        HttpServletResponse response,
        FilterChain filterChain
    ) throws ServletException, IOException {

        try {
            // 도메인에서 시스템 ID 추출
            String domain = request.getServerName();
            String sysId = domainResolver.resolveSystemId(domain);

            // 시스템 컨텍스트 설정
            SystemContext.setSystemId(sysId);

            log.debug("시스템 컨텍스트 설정: domain={}, sysId={}", domain, sysId);

        } catch (Exception e) {
            log.error("시스템 컨텍스트 설정 실패", e);
            // 기본 시스템 사용
            SystemContext.setSystemId("DEFAULT");
        }

        try {
            filterChain.doFilter(request, response);
        } finally {
            // 컨텍스트 정리
            SystemContext.clear();
        }
    }
}
```

**파일**: `src/main/java/egovframework/edu/system/util/SystemContext.java`

```java
package egovframework.edu.system.util;

public class SystemContext {

    private static final ThreadLocal<String> CONTEXT = new ThreadLocal<>();

    /**
     * 현재 시스템 ID 설정
     */
    public static void setSystemId(String sysId) {
        CONTEXT.set(sysId);
    }

    /**
     * 현재 시스템 ID 조회
     */
    public static String getCurrentSystemId() {
        String sysId = CONTEXT.get();
        if (sysId == null) {
            return "DEFAULT";
        }
        return sysId;
    }

    /**
     * 컨텍스트 정리
     */
    public static void clear() {
        CONTEXT.remove();
    }
}
```

**인수 조건**:
- [ ] 도메인에서 시스템 ID 정상 추출
- [ ] ThreadLocal으로 컨텍스트 관리
- [ ] 요청 종료 후 컨텍스트 정리

---

### T4-109: React 관리자 메인 UI

**파일**: `frontend/src/pages/admin/main/AdminMainPage.tsx`

```typescript
import { useEffect, useState } from 'react';
import { useAdminStore } from '@/stores/adminStore';
import { DashboardSummary } from '@/components/admin/DashboardSummary';
import { PendingMembers } from '@/components/admin/PendingMembers';
import { RecentPosts } from '@/components/admin/RecentPosts';
import { VisitorStats } from '@/components/admin/VisitorStats';
import { AdminNotices } from '@/components/admin/AdminNotices';

export const AdminMainPage: React.FC = () => {
  const {
    summary,
    pendingMembers,
    recentPosts,
    visitorStats,
    notices,
    loadSummary,
    loadPendingMembers,
    loadRecentPosts,
    loadVisitorStats,
    loadNotices,
  } = useAdminStore();

  useEffect(() => {
    loadSummary();
    loadPendingMembers();
    loadRecentPosts();
    loadVisitorStats(7);
    loadNotices();
  }, []);

  return (
    <div className="min-h-screen bg-gray-50">
      {/* 헤더 */}
      <header className="bg-white shadow">
        <div className="px-6 py-4">
          <h1 className="text-2xl font-bold text-gray-800">관리자 대시보드</h1>
          <p className="text-sm text-gray-500">
            시스템: {useAdminStore.getState().currentSystem?.sysNm}
          </p>
        </div>
      </header>

      <div className="p-6">
        {/* 요약 카드 */}
        <DashboardSummary data={summary} />

        {/* 승인 대기 회원 */}
        <div className="mt-6">
          <PendingMembers members={pendingMembers} />
        </div>

        <div className="grid grid-cols-2 gap-6 mt-6">
          {/* 최근 게시글 */}
          <RecentPosts posts={recentPosts} />

          {/* 방문자 통계 */}
          <VisitorStats stats={visitorStats} />
        </div>

        {/* 공지사항 */}
        <div className="mt-6">
          <AdminNotices notices={notices} />
        </div>
      </div>
    </div>
  );
};
```

**인수 조건**:
- [ ] 대시보드 요약 표시
- [ ] 승인 대기 회원 목록
- [ ] 최근 게시글 목록
- [ ] 방문자 통계 차트
- [ ] 공지사항 목록

---

## 3. 테스트 계획

### 3.1 단위 테스트

```java
// src/test/java/egovframework/edu/system/service/SystemServiceTest.java
@SpringBootTest
@Transactional
class SystemServiceTest {

    @Autowired
    private SystemService systemService;

    @Test
    @DisplayName("시스템 목록 조회")
    void testSelectSystemList() {
        // Given
        SystemVO systemVO = new SystemVO();
        systemVO.setSearchType("sysNm");
        systemVO.setKeyword("테스트");

        // When
        List<SystemVO> result = systemService.selectSystemList(systemVO);

        // Then
        assertThat(result).isNotNull();
    }

    @Test
    @DisplayName("시스템 등록 - 중복 ID")
    void testInsertSystem_DuplicateId() {
        // Given
        SystemVO systemVO = createSystemVO("TEST01");
        systemService.insertSystem(systemVO);

        // When & Then
        SystemVO duplicate = createSystemVO("TEST01");
        assertThatThrownBy(() -> systemService.insertSystem(duplicate))
            .isInstanceOf(DuplicateSystemIdException.class);
    }
}
```

### 3.2 통합 테스트

```java
// src/test/java/egovframework/edu/backup/integration/BackupIntegrationTest.java
@SpringBootTest(webEnvironment = RANDOM_PORT)
@AutoConfigureMockMvc
class BackupIntegrationTest {

    @Autowired
    private MockMvc mockMvc;

    @Test
    @WithMockUser(username = "admin", roles = "ADMIN")
    @DisplayName("백업 API 통합 테스트")
    void testBackupCrud() throws Exception {
        // 전체 백업
        mockMvc.perform(post("/api/v1/backup/totalBackup.do")
            .param("backupNm", "테스트 백업"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.backupId").exists())
            .andExpect(jsonPath("$.filePath").exists());

        // 백업 목록 조회
        mockMvc.perform(get("/api/v1/backup/selectBackupList.do"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$").isArray());
    }
}
```

### 3.3 E2E 테스트

```typescript
// frontend/src/e2e/admin.spec.ts
import { test, expect } from '@playwright/test';

test.describe('관리자 메인', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[name="mberId"]', 'admin');
    await page.fill('input[name="password"]', 'admin123!');
    await page.click('button[type="submit"]');
  });

  test('대시보드 표시', async ({ page }) => {
    await page.goto('/admin/main');

    // 요약 카드 확인
    await expect(page.locator('text=승인 대기 회원')).toBeVisible();
    await expect(page.locator('text=최근 게시글')).toBeVisible();

    // 통계 카드 확인
    await expect(page.locator('.stat-card')).toHaveCount(4);
  });

  test('시스템 관리', async ({ page }) => {
    await page.goto('/admin/system');

    // 시스템 목록 확인
    await expect(page.locator('table tbody tr')).toHaveCountGreaterThan(0);

    // 시스템 등록
    await page.click('text=시스템 등록');
    await page.fill('input[name="sysId"]', 'TEST01');
    await page.fill('input[name="sysNm"]', '테스트 시스템');
    await page.click('button[type="submit"]');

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
- [ ] 백업/복원 기능 검증 완료

### 4.2 코드 품질

- [ ] 테스트 커버리지 80% 이상
- [ ] 린트 경고 0개
- [ ] TypeScript strict 모드 통과
- [ ] 코드 리뷰 완료

### 4.3 성능

- [ ] 시스템 조회 API 응답 시간 < 200ms
- [ ] 백업 실행: 대용량 DB (1GB) < 5분
- [ ] 복원 실행: 대용량 DB (1GB) < 10분

### 4.4 보안

- [ ] 관리자 권한 검증
- [ ] 백업 파일 암호화 적용
- [ ] 복원 권한 검증
- [ ] 시스템별 데이터 격리

---

## 5. 의존 관계

```
T4-001 (시스템 테이블)
  ↓
T4-002, T4-003 (Mapper)
  ↓
T4-004 (SystemService) → T4-006 (API) → T4-012 (React UI)
  ↓
T4-005 (DataInitService)

T4-007 (백업 테이블)
  ↓
T4-008 (BackupMapper)
  ↓
T4-009 (BackupService) → T4-011 (API) → T4-013 (React UI)
  ↓
T4-014, T4-015 (pg_dump/restore)

T4-101 (ScheduleService) → T4-102 (Scheduler) → T4-108 (React UI)

T4-104 (공지사항 테이블)
  ↓
T4-105 (AdminMapper)
  ↓
T4-106 (AdminService) → T4-107 (API) → T4-109, T4-110 (React UI)
  ↓
T4-111 (대시보드 차트)
```
