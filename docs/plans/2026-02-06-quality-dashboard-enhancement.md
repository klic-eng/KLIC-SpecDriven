# Quality Metrics Dashboard Enhancement Plan

**Version**: 1.0
**Date**: 2026-02-06
**Status**: Proposal

## Current State

The Quality page (`web/src/pages/Quality.tsx`) already provides:
- TRUST+ 5-category scoring system
- Spec-level quality analysis
- Code quality violation display
- Filter by selected specs

## Proposed Enhancements

### 1. Service Layer Status API

Add new API endpoint to show Service Layer health:

```rust
// GET /api/service-status
{
  "services": {
    "SpecService": { "status": "healthy", "operations": ["create", "validate", "list", "status", "parse"] },
    "CodeService": { "status": "healthy", "operations": ["create", "analyze", "review", "fix", "quality", "status", "list"] },
    "CheckService": { "status": "healthy", "operations": ["compliance", "quality", "security", "spec", "all"] },
    "AnalyzeService": { "status": "healthy", "operations": ["gap", "impact", "sync", "diff", "mapping", "reverse"] }
  },
  "total_operations": 28,
  "healthy_services": 4
}
```

### 2. Real-time Quality Metrics

Add WebSocket endpoint for real-time quality updates:

```rust
// WS /api/quality/stream
{
  "type": "quality_update",
  "spec_id": "user-auth",
  "trust_score": 0.85,
  "violations": [
    { "file": "src/auth.rs", "rule": "complexity", "severity": "warning" }
  ]
}
```

### 3. Quality Trends

Add historical quality tracking:

```sql
-- New table for quality history
CREATE TABLE quality_snapshots (
  id SERIAL PRIMARY KEY,
  spec_id VARCHAR(255),
  trust_score DECIMAL(3,2),
  t_map DECIMAL(3,2),
  r_syntax DECIMAL(3,2),
  u_std DECIMAL(3,2),
  s_sec DECIMAL(3,2),
  t_cov DECIMAL(3,2),
  recorded_at TIMESTAMP DEFAULT NOW()
);
```

### 4. Dashboard Widgets

Add to main dashboard (`web/src/pages/Dashboard.tsx`):

```tsx
<StatCard
  title="TRUST Score"
  value="0.85"
  status="success"
  subtitle="+5% from last week"
/>
<StatCard
  title="Service Layer"
  value="4/4"
  status="success"
  subtitle="All services healthy"
/>
<StatCard
  title="Violations"
  value="12"
  status="warning"
  subtitle="3 critical, 9 medium"
/>
```

## Implementation Steps

### Phase 1: Service Status API (v0.3.0)

1. **Add handler** (`src/commands/web/handlers/service_status.rs`):
   ```rust
   pub async fn get_service_status() -> Json<ServiceStatusResponse>
   ```

2. **Register route** (`src/commands/web/mod.rs`):
   ```rust
   .route("/api/service-status", get(service_status::get_service_status))
   ```

3. **Frontend component** (`web/src/components/ServiceStatus.tsx`):
   ```tsx
   export function ServiceStatus() {
     const { data } = useServiceStatus();
     return <ServiceStatusCard services={data.services} />;
   }
   ```

### Phase 2: Quality Trends (v0.4.0)

1. **Add database schema** for quality snapshots
2. **Scheduled task** to capture quality metrics
3. **Trend chart component** using Recharts/Chart.js

### Phase 3: Real-time Updates (v0.5.0)

1. **WebSocket support** in Axum server
2. **Quality stream endpoint**
3. **Frontend WebSocket client**

## API Specifications

### GET /api/service-status

Response:
```json
{
  "services": {
    "SpecService": {
      "status": "healthy",
      "operations": ["create", "validate", "list", "status", "parse"],
      "latency_ms": 15
    },
    "CodeService": {
      "status": "healthy",
      "operations": ["create", "analyze", "review", "fix", "quality", "status", "list"],
      "latency_ms": 42
    },
    "CheckService": {
      "status": "healthy",
      "operations": ["compliance", "quality", "security", "spec", "all"],
      "latency_ms": 28
    },
    "AnalyzeService": {
      "status": "healthy",
      "operations": ["gap", "impact", "sync", "diff", "mapping", "reverse"],
      "latency_ms": 35
    }
  },
  "total_operations": 28,
  "healthy_services": 4,
  "average_latency_ms": 30
}
```

### GET /api/quality/trends?spec={spec}&days={days}

Response:
```json
{
  "spec_id": "user-auth",
  "period_days": 30,
  "snapshots": [
    {
      "date": "2026-01-01",
      "trust_score": 0.75,
      "t_map": 0.80,
      "r_syntax": 0.70,
      "u_std": 0.90,
      "s_sec": 0.60,
      "t_cov": 0.75
    },
    // ... more snapshots
  ],
  "trend": "improving",
  "change_percent": 12.5
}
```

## Frontend Components

### ServiceStatusBadge.tsx

```tsx
interface ServiceStatusBadgeProps {
  service: string;
  status: 'healthy' | 'degraded' | 'down';
  latency?: number;
}

export function ServiceStatusBadge({ service, status, latency }: ServiceStatusBadgeProps) {
  return (
    <div className="flex items-center gap-2 px-3 py-1 rounded-full bg-gray-100 dark:bg-gray-800">
      <StatusDot status={status} />
      <span className="text-sm font-medium">{service}</span>
      {latency && <span className="text-xs text-gray-500">{latency}ms</span>}
    </div>
  );
}
```

### QualityTrendChart.tsx

```tsx
export function QualityTrendChart({ data }: { data: QualitySnapshot[] }) {
  return (
    <LineChart data={data}>
      <CartesianGrid strokeDasharray="3 3" />
      <XAxis dataKey="date" />
      <YAxis domain={[0, 1]} />
      <Tooltip />
      <Legend />
      <Line type="monotone" dataKey="trust_score" stroke="#3b82f6" strokeWidth={2} />
    </LineChart>
  );
}
```

## Priority

| Feature | Priority | Version |
|---------|----------|---------|
| Service Status API | High | v0.3.0 |
| Dashboard Widgets | High | v0.3.0 |
| Quality Trends | Medium | v0.4.0 |
| Real-time Updates | Low | v0.5.0 |

## References

- [Quality Page](../../web/src/pages/Quality.tsx)
- [Service Layer](../../src/services/)
- [Web Handlers](../../src/commands/web/handlers/)
