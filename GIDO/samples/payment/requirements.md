# Payment System - 요구사항 명세서

> GIDO Style + EARS + RFC 2119 형식

## 1. 기능 요구사항 (G-FUN: Functional)

### 1.1 결제 처리

**G-FUN-PAY-001**: WHEN 사용자가 결제를 요청하면
    THE SYSTEM SHALL PG사 API를 호출하여 결제를 처리해야 한다 (MUST)

**G-FUN-PAY-002**: WHEN 결제가 성공하면
    THE SYSTEM SHALL 주문 상태를 PAID로 변경하고 영수증을 발급해야 한다 (MUST)

**G-FUN-PAY-003**: WHEN 결제가 실패하면
    THE SYSTEM SHALL 실패 사유를 사용자에게 표시하고 재시도 옵션을 제공해야 한다 (MUST)

### 1.2 환불 처리

**G-FUN-PAY-010**: WHEN 사용자가 환불을 요청하면
    THE SYSTEM SHALL 관리자 승인 대기 상태로 환불 요청을 생성해야 한다 (MUST)

**G-FUN-PAY-011**: WHEN 관리자가 환불을 승인하면
    THE SYSTEM SHALL PG사 환불 API를 호출하고 결과를 기록해야 한다 (MUST)

---

## 2. 운영/품질 요구사항 (G-OPS: Operational)

**G-OPS-PAY-001**: THE SYSTEM SHALL 결제 요청을 3초 이내에 처리해야 한다 (MUST)

**G-OPS-PAY-002**: THE SYSTEM SHALL 모든 결제 정보를 AES-256으로 암호화해야 한다 (MUST)

**G-OPS-PAY-003**: THE SYSTEM SHOULD 결제 실패 시 3회까지 자동 재시도해야 한다

---

## 3. 비즈니스 요구사항 (G-BIZ: Business Logic)

**G-BIZ-PAY-001**: WHEN 할인 코드가 적용되면
    THE SYSTEM SHALL 최종 가격에서 할인율을 차감해야 한다 (MUST)

**G-BIZ-PAY-002**: WHEN 결제 금액이 100만원을 초과하면
    THE SYSTEM SHALL 추가 본인인증을 요구해야 한다 (MUST)

**G-BIZ-PAY-003**: THE SYSTEM SHOULD 첫 결제 시 10% 할인을 자동 적용해야 한다

---

## 4. 데이터 요구사항 (G-DAT: Data Schema)

**G-DAT-PAY-001**: Payment 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `order_id`: UUID (FK → Order)
- `amount`: DECIMAL(12,2) NOT NULL
- `currency`: VARCHAR(3) DEFAULT 'KRW'
- `status`: ENUM('pending', 'paid', 'failed', 'refunded')
- `pg_transaction_id`: VARCHAR(100)
- `created_at`: TIMESTAMP
- `paid_at`: TIMESTAMP NULL

**G-DAT-PAY-002**: Refund 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `payment_id`: UUID (FK → Payment)
- `amount`: DECIMAL(12,2) NOT NULL
- `reason`: TEXT
- `status`: ENUM('pending', 'approved', 'rejected', 'completed')
- `approved_by`: UUID (FK → User) NULL
- `created_at`: TIMESTAMP
- `completed_at`: TIMESTAMP NULL
