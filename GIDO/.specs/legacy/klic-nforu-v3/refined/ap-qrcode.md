# QR코드 관리 (QmQr)

---
module_id: "ap-qrcode"
module_name: "QR코드 관리"
module_name_en: "QR Code Management"
source_controller: "QmQrController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
QR코드를 생성하고 관리하며, 다운로드 기능을 제공한다.

### 1.2 주요 기능
- QR코드 CRUD
- QR코드 이미지 생성
- QR코드 다운로드
- 시스템별 QR코드 관리

---

## 2. 기능 요구사항 (G-SFR-QM-*)

### 2.1 QR코드 목록 조회

🟢 **[G-SFR-QM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 QR코드 관리 페이지에 접근하면 (`selectQrCodeSysList`)
THE SYSTEM **MUST** 시스템별 QR코드 목록을 표시해야 한다

🟢 **[G-SFR-QM-002]** MVP _(confidence: 95%)_
WHEN QR코드 목록을 조회하면 (`selectQrCodeList`)
THE SYSTEM **MUST** 등록된 QR코드를 표시해야 한다
- 표시 항목: QR코드명, 연결URL, 이미지, 생성일

🟢 **[G-SFR-QM-003]** MVP _(confidence: 95%)_
WHEN QR코드 상세 정보를 조회하면 (`selectQrCodeInfo`)
THE SYSTEM **MUST** 해당 QR코드의 전체 정보를 표시해야 한다

### 2.2 QR코드 등록/수정/삭제

🟢 **[G-SFR-QM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 QR코드 등록을 요청하면 (`insertQrCodeInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- QR코드명 (필수)
- 연결 URL (필수)
- 크기 (선택, 기본: 200x200)
- 설명 (선택)

🟢 **[G-SFR-QM-011]** MVP _(confidence: 95%)_
WHEN QR코드 등록이 완료되면
THE SYSTEM **MUST** QR코드 이미지를 자동 생성해야 한다

🟢 **[G-SFR-QM-012]** MVP _(confidence: 95%)_
WHEN 관리자가 QR코드 수정을 요청하면 (`updateQrCodeInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장하고 QR코드를 재생성해야 한다

🟢 **[G-SFR-QM-013]** MVP _(confidence: 95%)_
WHEN 관리자가 QR코드 삭제를 요청하면 (`deleteQrCodeInfo`)
THE SYSTEM **MUST** 해당 QR코드를 삭제해야 한다

### 2.3 QR코드 다운로드

🟢 **[G-SFR-QM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 QR코드 다운로드를 요청하면 (`qrCodeDownload`)
THE SYSTEM **MUST** QR코드 이미지를 다운로드해야 한다
- 지원 형식: PNG, JPG

---

## 3. 인터페이스 요구사항 (G-INR-QM-*)

🟢 **[G-INR-QM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/qm/qr/selectQrCodeSysList.do` | 시스템별 목록 |
| GET | `/apple/qm/qr/selectQrCodeList.do` | QR코드 목록 |
| GET | `/apple/qm/qr/insertQrCodePage.do` | 등록 화면 |
| POST | `/apple/qm/qr/insertQrCodeInfo.do` | QR코드 등록 |
| GET | `/apple/qm/qr/selectQrCodeInfo.do` | QR코드 상세 |
| POST | `/apple/qm/qr/updateQrCodeInfo.do` | QR코드 수정 |
| POST | `/apple/qm/qr/deleteQrCodeInfo.do` | QR코드 삭제 |
| GET | `/apple/qm/qr/qrCodeDownload.do` | QR코드 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-QM-*)

🟢 **[G-DAR-QM-001]** MVP
```yaml
QrCode:
  qr_id: integer (PK, QR코드ID)
  qr_nm: string (QR코드명)
  qr_url: string (연결 URL)
  qr_img: string (이미지 경로)
  qr_size: integer (크기 px)
  qr_dc: string (설명)
  sys_id: string (시스템ID)
  creat_dt: datetime (생성일)
  updt_dt: datetime (수정일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/qm/web/QmQrController.java
Methods: 8
Confidence: 92% (AI refined from 64%)
```
