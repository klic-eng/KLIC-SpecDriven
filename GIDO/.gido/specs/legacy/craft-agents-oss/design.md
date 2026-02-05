---
spec_id: "craft-agents-oss"
version: "1.0.0"
---

# Craft Agents Oss - 설계 문서

## 1. 아키텍처

```mermaid
graph TD
    subgraph System["시스템 구조"]
        M0["Status Icon"]
        M1["Label Badge Row"]
        M2["InputSettingsPage"]
        M3["LeftSidebar"]
        M4["Fading Text"]
        M5["Scroll Area"]
        M6["StreamingMarkdown"]
        M7["Bash Validator"]
        M8["ShikiDiffViewer"]
        M9["SettingsNavigator"]
    end
```

## 2. 파일 구조

```
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-file-open.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-navigation-state.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-platform-check.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-hardcoded-path-separator.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-localstorage.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint.config.mjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/scripts/afterPack.cjs
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/scripts/copy-assets.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/index.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/ipc.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/logger.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/menu.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/onboarding.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/sessions.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/shell-env.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/thumbnail-protocol.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-manager.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/preload/index.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/App.tsx
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/overlay.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/sessions.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/skills.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/sources.ts
/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/apisetup/ApiKeyInput.tsx
... and 560 more files
```

## 3. 데이터 모델

> 역공학으로 추출된 데이터 구조입니다. 상세 정의는 소스 코드를 참조하세요.

### UpdateOnLaunchResult

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts`

### DeepLinkTarget

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts`

### DeepLinkResult

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts`

### DeepLinkNavigation

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts`

### LoadPreferences

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts`

### UserPreferences

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts`

### ConfigWatcherCallbacks

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts`

### ConfigWatcher

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts`

### SearchMatch

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts`

### SessionSearchResult

> Source: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts`

