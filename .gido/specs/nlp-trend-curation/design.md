---
template: gido/design
version: 1.0.0
format: architecture
description: NLP 기반 트렌드 큐레이션 플랫폼 설계
---

# NLP 기반 실시간 트렌드 큐레이션 & 얼리 시그널 플랫폼 Design

> Spec: nlp-trend-curation
> Version: 1.0.0
> Created: 2026-02-10

## Architecture Overview

### System Context

```mermaid
graph LR
    subgraph "Trend Curation Platform"
        UI[Web UI]
        API[API Server]
        Crawler[Crawler Service]
        NLP[NLP Engine]
        Scorer[Trend Scorer]
        DB[(PostgreSQL)]
        Cache[(Redis)]
    end

    User((User)) -->|Browse Ranking| UI
    UI -->|REST API| API
    API -->|Query| Cache
    API -->|Persist| DB
    Crawler -->|Collect Reviews| DB
    NLP -->|Analyze Sentiment| DB
    Scorer -->|Calculate Score| DB
    Scorer -->|Cache Ranking| Cache
    Crawler -->|Fetch| ToyMaster[ToyMaster.kr]
    Crawler -->|Fetch| SNS[Instagram/YouTube]
    UI -->|Affiliate Link| Coupang[Coupang Partners]
```

### Component Diagram

```mermaid
graph TB
    subgraph "Presentation Layer"
        WEB[React Web App]
        MOB[Mobile Web]
    end

    subgraph "API Layer"
        REST[REST API]
        GW[API Gateway]
    end

    subgraph "Service Layer"
        Crawler[Crawler Service]
        Filter[Ad Filter Service]
        NLP[Sentiment Analysis]
        Scorer[Trend Scorer]
        Ranking[Ranking Service]
        Affili[Affiliate Service]
    end

    subgraph "Data Layer"
        PG[(PostgreSQL)]
        RD[(Redis)]
        S3[(S3/Images)]
    end

    WEB --> REST
    MOB --> REST
    REST --> GW
    GW --> Ranking
    GW --> Affili
    Crawler --> Filter
    Filter --> NLP
    NLP --> Scorer
    Scorer --> Ranking
    Ranking --> RD
    Ranking --> PG
    Crawler --> PG
    Affili --> PG
```

---

## Data Model

### ERD

```mermaid
erDiagram
    PRODUCT ||--o{ REVIEW : has
    PRODUCT ||--o{ RANKING : appears_in
    PRODUCT ||--o| CLICK : generates
    PRODUCT {
        uuid id PK
        string name
        string category
        string image_url
        string purchase_url
        decimal price
        timestamp created_at
    }

    REVIEW ||--|| SENTIMENT : has
    REVIEW {
        uuid id PK
        uuid product_id FK
        string source
        string author_nickname
        text content
        jsonb tags
        boolean is_sponsored
        boolean is_verified_purchase
        timestamp created_at
    }

    SENTIMENT {
        uuid id PK
        uuid review_id FK
        float score
        float confidence
        jsonb keywords
        timestamp analyzed_at
    }

    RANKING {
        uuid id PK
        uuid product_id FK
        int rank
        float trend_score
        float trust_score
        float sentiment_score
        boolean early_signal
        string gender_filter
        string age_filter
        timestamp calculated_at
    }

    CLICK {
        uuid id PK
        uuid product_id FK
        string affiliate_id
        string user_agent
        string referrer
        timestamp clicked_at
    }
```

### Entities (TypeScript)

```typescript
interface Product {
  id: string;
  name: string;
  category: 'toy' | 'electronics' | 'beauty' | 'fashion';
  imageUrl: string;
  purchaseUrl: string;
  price: number;
  createdAt: Date;
  updatedAt: Date;
}

interface Review {
  id: string;
  productId: string;
  source: 'toymaster' | 'instagram' | 'youtube' | 'tiktok';
  authorNickname: string;
  content: string;
  tags: string[];
  isSponsored: boolean;
  isVerifiedPurchase: boolean;
  sentiment?: Sentiment;
  createdAt: Date;
}

interface Sentiment {
  id: string;
  reviewId: string;
  score: number;      // -1.0 to +1.0
  confidence: number; // 0.0 to 1.0
  keywords: string[];
  analyzedAt: Date;
}

interface TrendScore {
  id: string;
  productId: string;
  rank: number;
  trendScore: number;      // 0-100
  trustScore: number;      // 0-100
  sentimentScore: number;  // 0-100
  mentionCount: number;
  earlySignal: boolean;
  genderFilter: 'male' | 'female' | 'all';
  ageFilter: '10s' | '20s' | '30s' | '40s' | 'all';
  calculatedAt: Date;
}
```

### Database Schema (SQL)

```sql
-- Products
CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(500) NOT NULL,
    category VARCHAR(50) NOT NULL DEFAULT 'toy',
    image_url TEXT,
    purchase_url TEXT NOT NULL,
    price DECIMAL(10, 2),
    source_product_id VARCHAR(255),
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_products_category ON products(category);
CREATE INDEX idx_products_source ON products(source_product_id);

-- Reviews
CREATE TABLE reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    source VARCHAR(50) NOT NULL,
    author_nickname VARCHAR(255),
    content TEXT NOT NULL,
    tags JSONB DEFAULT '[]'::jsonb,
    is_sponsored BOOLEAN DEFAULT FALSE,
    is_verified_purchase BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT NOW(),
    UNIQUE(source, author_nickname, created_at, content)
);

CREATE INDEX idx_reviews_product ON reviews(product_id);
CREATE INDEX idx_reviews_sponsored ON reviews(is_sponsored);
CREATE INDEX idx_reviews_verified ON reviews(is_verified_purchase);
CREATE INDEX idx_reviews_created ON reviews(created_at DESC);

-- Sentiments
CREATE TABLE sentiments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    review_id UUID NOT NULL REFERENCES reviews(id) ON DELETE CASCADE,
    score DECIMAL(4, 3) NOT NULL,  -- -1.000 to +1.000
    confidence DECIMAL(4, 3),      -- 0.000 to 1.000
    keywords JSONB DEFAULT '[]'::jsonb,
    analyzed_at TIMESTAMP DEFAULT NOW(),
    UNIQUE(review_id)
);

CREATE INDEX idx_sentiments_score ON sentiments(score);

-- Trend Scores / Rankings
CREATE TABLE trend_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    rank INTEGER NOT NULL,
    trend_score DECIMAL(5, 2) NOT NULL,      -- 0.00 to 100.00
    trust_score DECIMAL(5, 2) NOT NULL,      -- 0.00 to 100.00
    sentiment_score DECIMAL(5, 2) NOT NULL,  -- 0.00 to 100.00
    mention_count INTEGER DEFAULT 0,
    early_signal BOOLEAN DEFAULT FALSE,
    gender_filter VARCHAR(10) DEFAULT 'all',
    age_filter VARCHAR(10) DEFAULT 'all',
    calculated_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_trend_scores_rank ON trend_scores(rank);
CREATE INDEX idx_trend_scores_filter ON trend_scores(gender_filter, age_filter);
CREATE INDEX idx_trend_scores_early_signal ON trend_scores(early_signal) WHERE early_signal = TRUE;
CREATE INDEX idx_trend_scores_calculated ON trend_scores(calculated_at DESC);

-- Affiliate Clicks
CREATE TABLE affiliate_clicks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    affiliate_id VARCHAR(100),
    user_agent TEXT,
    referrer TEXT,
    ip_address INET,
    clicked_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_affiliate_clicks_product ON affiliate_clicks(product_id);
CREATE INDEX idx_affiliate_clicks_date ON affiliate_clicks(clicked_at DESC);
```

---

## API Design

### Endpoints

| Method | Path | Description | Auth |
|--------|------|-------------|------|
| GET | /api/health | Health check | No |
| GET | /api/ranking | Get trend ranking | No |
| GET | /api/ranking/:productId | Get product score | No |
| GET | /api/products | List products | No |
| GET | /api/products/:id | Get product detail | No |
| GET | /api/reviews/:productId | Get product reviews | No |
| POST | /api/crawl/trigger | Trigger manual crawl | Yes |
| GET | /api/admin/stats | Admin statistics | Yes |
| POST | /api/click/track | Track affiliate click | No |

### Request/Response Examples

**GET /api/ranking**

Query: `?gender=all&age=all&limit=100`

Response (200 OK):
```json
{
  "timestamp": "2026-02-10T10:00:00Z",
  "filters": {
    "gender": "all",
    "age": "all"
  },
  "ranking": [
    {
      "rank": 1,
      "productId": "uuid-xxx",
      "name": "티니핑 시즌 3 인형",
      "category": "toy",
      "trendScore": 95.3,
      "sentimentScore": 87.5,
      "trustScore": 92.0,
      "earlySignal": true,
      "imageUrl": "https://...",
      "purchaseUrl": "https://coupang.com/...",
      "price": 25000
    }
  ]
}
```

**POST /api/click/track**

Request:
```json
{
  "productId": "uuid-xxx",
  "affiliateId": "coupang",
  "referrer": "https://trend-curation.com"
}
```

Response (201 Created):
```json
{
  "clickId": "uuid-yyy",
  "trackingUrl": "https://coupang.com/...?aff=xxx"
}
```

### Error Responses

| Status | Code | Message |
|--------|------|---------|
| 400 | VALIDATION_ERROR | Invalid input parameters |
| 401 | UNAUTHORIZED | Authentication required |
| 404 | NOT_FOUND | Product not found |
| 429 | RATE_LIMIT_EXCEEDED | Too many requests |
| 500 | INTERNAL_ERROR | Server error |

---

## Sequence Diagrams

### Trend Ranking Flow

```mermaid
sequenceDiagram
    participant U as User
    participant W as Web UI
    participant A as API
    participant R as Redis
    participant P as PostgreSQL
    participant C as Crawler
    participant N as NLP Engine

    U->>W: Request ranking page
    W->>A: GET /api/ranking
    A->>R: Check cache
    alt Cache Hit
        R-->>A: Cached ranking
    else Cache Miss
        A->>P: Query trend scores
        P-->>A: Ranking data
        A->>R: Cache result (10min)
    end
    A-->>W: Return ranking
    W-->>U: Display ranking

    Note over C,N: Background (every 10min)
    C->>P: Fetch new reviews
    C->>N: Analyze sentiment
    N->>P: Store sentiments
    P->>P: Recalculate scores
    P->>R: Invalidate cache
```

### Affiliate Click Flow

```mermaid
sequenceDiagram
    participant U as User
    participant W as Web UI
    participant A as API
    participant P as PostgreSQL
    participant C as Coupang

    U->>W: Click purchase link
    W->>A: POST /api/click/track
    A->>P: Store click event
    P-->>A: Click created
    A-->>W: Return tracking URL
    W->>C: Redirect to Coupang
    C-->>U: Product page
    Note over C: If purchase → 3% commission
```

---

## State Diagrams

### Review Processing State

```mermaid
stateDiagram-v2
    [*] --> Pending: Review collected
    Pending --> Analyzing: Sentiment analysis
    Analyzing --> Scored: Score calculated
    Analyzing --> Failed: Analysis error
    Scored --> Ranked: Ranking updated
    Ranked --> [*]
    Failed --> [*]

    note right of Pending
        Ad filtering complete
        Trust score assigned
    end note

    note right of Scored
        Sentiment: -1.0 ~ +1.0
        Trust: 0 ~ 100
    end note
```

---

## Security Design

### Authentication

- Method: JWT Bearer Token (admin only)
- Token Expiry: 24 hours
- Admin endpoints: `/api/admin/*`

### Rate Limiting

| Endpoint | Limit | Window |
|----------|-------|--------|
| GET /api/ranking | 100 req | 1 minute |
| POST /api/click/track | 60 req | 1 minute |
| POST /api/crawl/trigger | 10 req | 1 hour |

### Data Protection

- Database: SSL/TLS
- API: HTTPS only
- Passwords: N/A (no user auth for MVP)
- Sensitive data: No PII stored

---

## Technology Stack

| Layer | Technology | Justification |
|-------|------------|---------------|
| Frontend | React 19, TypeScript, Tailwind 4 | Modern, fast, responsive |
| Backend | Python 3.11, FastAPI | NLP ecosystem (transformers, torch) |
| Database | PostgreSQL 16 | JSON support, reliability |
| Cache | Redis 7.2 | Fast ranking cache |
| NLP | KoBERT, HuggingFace | Korean sentiment analysis |
| Crawling | BeautifulSoup4, aiohttp | Async web scraping |
| Hosting | AWS EC2 / Lambda | Scalable infrastructure |
| CDN | CloudFront | Image delivery |

### NLP Model

```python
# KoBERT for Korean sentiment analysis
model = "monologg/kobert"
tokenizer = "monologg/kobert"

# Fine-tuning dataset
- Korean movie reviews (Naver)
- Product reviews (custom)
- Labels: negative (0), neutral (1), positive (2)

# Inference
def analyze_sentiment(text: str) -> float:
    # Returns -1.0 to +1.0
    pass
```

---

## Traceability

| Requirement | Design Component | File |
|-------------|------------------|------|
| G-SFR-DATA-001 | Crawler Service | `src/crawler/` |
| G-SFR-FILTER-001 | AdFilter Service | `src/filter/` |
| G-SFR-NLP-001 | SentimentAnalyzer | `src/nlp/` |
| G-SFR-SCORE-001 | TrendScorer | `src/scoring/` |
| G-SFR-UI-001 | RankingPage | `web/src/pages/Ranking.tsx` |
| G-BIR-API-001 | GET /api/ranking | `src/api/ranking.py` |
| G-SNR-PERF-001 | Redis Cache | `src/cache/` |
| G-SNR-SEC-001 | RateLimiter | `src/middleware/` |

---

## Open Questions

- [ ] KoBERT 호스팅: Lambda vs EC2 (GPU)?
- [ ] 크롤링 법적 이슈: ToyMaster.kr robots.txt 확인 필요
- [ ] 쿠팡 파트너스 승인 진행 상태?
- [ ] 초기 리뷰 데이터 확보 방법 (백업 데이터 있는지)?

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-10 | | Initial design |
