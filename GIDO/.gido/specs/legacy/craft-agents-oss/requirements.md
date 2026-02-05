---
spec_id: "craft-agents-oss"
version: "1.0.0"
status: draft
tier: core
created: "2026-02-03"
updated: "2026-02-03"
author: "GIDO Reverse Engineering"
description: "590개 소스 파일에서 역공학으로 추출한 스펙"
standards:
  - "EARS (Easy Approach to Requirements Syntax)"
  - "RFC 2119 키워드"
related_files:
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-file-open.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-navigation-state.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-direct-platform-check.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-hardcoded-path-separator.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint-rules/no-localstorage.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/eslint.config.mjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/scripts/afterPack.cjs"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/scripts/copy-assets.ts"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts"
  - "/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts"
---

# Craft Agents Oss

## 1. 개요

590개 소스 파일에서 역공학으로 자동 추출된 스펙입니다. 신뢰도 63.6%.

### 1.1 표준 준수 (Standard Compliance)

| 표준 | 버전 | 적용 범위 |
|------|------|----------|
| EARS (Easy Approach to Requirements Syntax) | - | 요구사항 형식 |
| RFC 2119 | - | MUST/SHOULD/MAY 키워드 |

## 2. 사용자 스토리 (User Stories)

### 2.1 페르소나

| 페르소나 | 설명 | 목표 |
|----------|------|------|
| 시스템 사용자 | 역공학으로 추출된 기능 사용자 | 기능 활용 |
| 개발자 | 코드 유지보수 담당 | 스펙 기반 개발 |

### 2.2 User Story 목록

## 3. 기능 요구사항 (Functional Requirements)

### 3.1 Chat

🔵 **[G-SFR-396]** Core - GetFileTypeLabel
THE SYSTEM SHALL `getFileTypeLabel`함수  (입력: type: : AttachmentType, mimeType: : string, fileName: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/attachment-helpers.tsx` - `getFileTypeLabel`

🔵 **[G-SFR-397]** Core - DeriveTurnPhase
THE SYSTEM SHALL `deriveTurnPhase`함수  (입력: turn: : AssistantTurn)를 통해 deriveTurnPhase 작업을 수행해야 한다 -> : TurnPhase
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `deriveTurnPhase`

🔵 **[G-SFR-398]** Core - ShouldShowThinkingIndicator
THE SYSTEM SHALL `shouldShowThinkingIndicator`함수  (입력: phase: : TurnPhase, isBuffering: : boolean)를 통해 필요 여부를 확인해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `shouldShowThinkingIndicator`

🔵 **[G-SFR-399]** Core - GroupMessagesByTurn
THE SYSTEM SHALL `groupMessagesByTurn`함수  (입력: messages: : Message[])를 통해 groupMessagesByTurn 작업을 수행해야 한다 -> : Turn[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `groupMessagesByTurn`

🔵 **[G-SFR-400]** Core - IsLastTurnStreaming
THE SYSTEM SHALL `isLastTurnStreaming`함수  (입력: turns: : Turn[])를 통해 isLastTurnStreaming 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `isLastTurnStreaming`

🔵 **[G-SFR-401]** Core - ComputeLastChildSet
THE SYSTEM SHALL `computeLastChildSet`함수  (입력: activities: : ActivityItem[])를 통해 결과를 계산해야 한다 -> : Set<string>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `computeLastChildSet`

🔵 **[G-SFR-402]** Core - IsActivityGroup
THE SYSTEM SHALL `isActivityGroup`함수  (입력: item: : ActivityItem | ActivityGroup)를 통해 isActivityGroup 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `isActivityGroup`

🔵 **[G-SFR-403]** Core - GroupActivitiesByParent
THE SYSTEM SHALL `groupActivitiesByParent`함수  (입력: activities: : ActivityItem[])를 통해 groupActivitiesByParent 작업을 수행해야 한다 -> : (ActivityItem | ActivityGroup)[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `groupActivitiesByParent`

🔵 **[G-SFR-404]** Core - CountTotalActivities
THE SYSTEM SHALL `countTotalActivities`함수  (입력: items: : (ActivityItem | ActivityGroup)[])를 통해 countTotalActivities 작업을 수행해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `countTotalActivities`

### 3.2 App Shell

🔵 **[G-SFR-019]** Core - UseAutoGrow
THE SYSTEM SHALL `useAutoGrow`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/input/useAutoGrow.ts` - `useAutoGrow`

### 3.3 Markdown

🔵 **[G-SFR-407]** Core - UseCollapsibleMarkdown
THE SYSTEM SHALL `useCollapsibleMarkdown`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : CollapsibleMarkdownContextValue | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/CollapsibleMarkdownContext.tsx` - `useCollapsibleMarkdown`

🔵 **[G-SFR-408]** Core - DetectLinks
THE SYSTEM SHALL `detectLinks`함수  (입력: text: : string)를 통해 detectLinks 작업을 수행해야 한다 -> : DetectedLink[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/linkify.ts` - `detectLinks`

🔵 **[G-SFR-409]** Core - PreprocessLinks
THE SYSTEM SHALL `preprocessLinks`함수  (입력: text: : string)를 통해 preprocessLinks 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/linkify.ts` - `preprocessLinks`

### 3.4 Code Viewer

🔵 **[G-SFR-405]** Core - GetLanguageFromPath
THE SYSTEM SHALL `getLanguageFromPath`함수  (입력: filePath: : string, explicit: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/code-viewer/language-map.ts` - `getLanguageFromPath`

🔵 **[G-SFR-406]** Core - TruncateFilePath
THE SYSTEM SHALL `truncateFilePath`함수  (입력: filePath: : string, maxLength)를 통해 truncateFilePath 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/code-viewer/language-map.ts` - `truncateFilePath`

### 3.5 Terminal

🔵 **[G-SFR-412]** Core - StripAnsi
THE SYSTEM SHALL `stripAnsi`함수  (입력: input: : string)를 통해 stripAnsi 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/terminal/ansi-parser.ts` - `stripAnsi`

🔵 **[G-SFR-413]** Core - IsGrepContentOutput
THE SYSTEM SHALL `isGrepContentOutput`함수  (입력: output: : string)를 통해 isGrepContentOutput 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/terminal/ansi-parser.ts` - `isGrepContentOutput`

### 3.6 Overlay

🔵 **[G-SFR-410]** Core - DetectLanguage
THE SYSTEM SHALL `detectLanguage`함수  (입력: content: : string)를 통해 detectLanguage 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/GenericOverlay.tsx` - `detectLanguage`

🔵 **[G-SFR-411]** Core - DetectLanguageFromPath
THE SYSTEM SHALL `detectLanguageFromPath`함수  (입력: filePath: : string)를 통해 detectLanguageFromPath 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/GenericOverlay.tsx` - `detectLanguageFromPath`

### 3.7 Ui

🔵 **[G-SFR-020]** Core - GetEditConfig
THE SYSTEM SHALL `getEditConfig`함수  (입력: key: : EditContextKey, location: : string)를 통해 값을 조회해야 한다 -> : EditConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `getEditConfig`

🔵 **[G-SFR-021]** Core - BuildEditPrompt
THE SYSTEM SHALL `buildEditPrompt`함수  (입력: context: : EditContext, userInstructions: : string)를 통해 객체를 구축해야 한다 -> : EditPromptResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `buildEditPrompt`

🔵 **[G-SFR-022]** Core - FilterItems
THE SYSTEM SHALL `filterItems`함수  (입력: items: : LabelMenuItem[], filter: : string)를 통해 필터링을 수행해야 한다 -> : LabelMenuItem[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-menu.tsx` - `filterItems`

🔵 **[G-SFR-023]** Core - FilterStates
THE SYSTEM SHALL `filterStates`함수  (입력: states: : TodoState[], filter: : string)를 통해 필터링을 수행해야 한다 -> : TodoState[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-menu.tsx` - `filterStates`

🔵 **[G-SFR-024]** Core - IsValidMentionTrigger
THE SYSTEM SHALL `isValidMentionTrigger`함수  (입력: textBeforeCursor: : string, atPosition: : number)를 통해 isValidMentionTrigger 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/mention-menu.tsx` - `isValidMentionTrigger`

🔵 **[G-SFR-025]** Core - UseMenuComponents
THE SYSTEM SHALL `useMenuComponents`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : MenuComponents
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/menu-context.tsx` - `useMenuComponents`

### 3.8 General

🔵 **[G-SFR-001]** Core - InstallUpdate
THE SYSTEM SHALL `installUpdate`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts` - `installUpdate`

🔵 **[G-SFR-002]** Core - CheckForUpdatesOnLaunch
THE SYSTEM SHALL `checkForUpdatesOnLaunch`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : Promise<UpdateOnLaunchResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts` - `checkForUpdatesOnLaunch`

🔵 **[G-SFR-003]** Core - HandleDeepLink
THE SYSTEM SHALL `handleDeepLink`함수  (입력: url: : string, windowManager: : WindowManager)를 통해 이벤트를 처리해야 한다 -> : Promise<DeepLinkResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts` - `handleDeepLink`

🔵 **[G-SFR-004]** Core - CreateConfigWatcher
THE SYSTEM SHALL `createConfigWatcher`함수  (입력: workspaceId: : string, callbacks: : ConfigWatcherCallbacks)를 통해 새 리소스를 생성해야 한다 -> : ConfigWatcher
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts` - `createConfigWatcher`

🔵 **[G-SFR-005]** Core - CreateApplicationMenu
THE SYSTEM SHALL `createApplicationMenu`함수  (입력: windowManager: : WindowManager)를 통해 새 리소스를 생성해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/menu.ts` - `createApplicationMenu`

🔵 **[G-SFR-006]** Core - RebuildMenu
THE SYSTEM SHALL `rebuildMenu`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/menu.ts` - `rebuildMenu`

🔵 **[G-SFR-007]** Core - InitNotificationService
THE SYSTEM SHALL `initNotificationService`함수  (입력: wm: : WindowManager)를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `initNotificationService`

🔵 **[G-SFR-008]** Core - ShowNotification
THE SYSTEM SHALL `showNotification`함수  (입력: title: : string, body: : string, workspaceId: : string, sessionId: : string)를 통해 showNotification 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `showNotification`

🔵 **[G-SFR-009]** Core - InitBadgeIcon
THE SYSTEM SHALL `initBadgeIcon`함수  (입력: iconPath: : string)를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `initBadgeIcon`

🔵 **[G-SFR-010]** Core - UpdateBadgeCount
THE SYSTEM SHALL `updateBadgeCount`함수  (입력: count: : number)를 통해 항목을 갱신해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `updateBadgeCount`

🔵 **[G-SFR-011]** Core - ClearBadgeCount
THE SYSTEM SHALL `clearBadgeCount`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `clearBadgeCount`

🔵 **[G-SFR-012]** Core - InitInstanceBadge
THE SYSTEM SHALL `initInstanceBadge`함수  (입력: number: : number)를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/notifications.ts` - `initInstanceBadge`

🔵 **[G-SFR-013]** Core - RegisterOnboardingHandlers
THE SYSTEM SHALL `registerOnboardingHandlers`함수  (입력: sessionManager: : SessionManager)를 통해 registerOnboardingHandlers 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/onboarding.ts` - `registerOnboardingHandlers`

🔵 **[G-SFR-014]** Core - SearchSessions
THE SYSTEM SHALL `searchSessions`함수  (입력: query: : string, sessionsDir: : string, options: : SearchOptions)를 통해 검색을 수행해야 한다 -> : Promise<SessionSearchResult[]>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts` - `searchSessions`

🔵 **[G-SFR-015]** Core - RegisterThumbnailScheme
THE SYSTEM SHALL `registerThumbnailScheme`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/thumbnail-protocol.ts` - `registerThumbnailScheme`

🔵 **[G-SFR-016]** Core - RegisterThumbnailHandler
THE SYSTEM SHALL `registerThumbnailHandler`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/thumbnail-protocol.ts` - `registerThumbnailHandler`

🔵 **[G-SFR-017]** Core - ClearWindowState
THE SYSTEM SHALL `clearWindowState`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `clearWindowState`

🔵 **[G-SFR-018]** Core - ExtractSessionMeta
THE SYSTEM SHALL `extractSessionMeta`함수  (입력: session: : Session)를 통해 extractSessionMeta 작업을 수행해야 한다 -> : SessionMeta
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/sessions.ts` - `extractSessionMeta`

🔵 **[G-SFR-026]** Core - UseOptionalAppShellContext
THE SYSTEM SHALL `useOptionalAppShellContext`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : AppShellContextType | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `useOptionalAppShellContext`

🔵 **[G-SFR-027]** Core - UseAppShellContext
THE SYSTEM SHALL `useAppShellContext`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : AppShellContextType
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `useAppShellContext`

🔵 **[G-SFR-028]** Core - UseSession
THE SYSTEM SHALL `useSession`함수  (입력: sessionId: : string)를 통해 useSession 작업을 수행해야 한다 -> : Session | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `useSession`

🔵 **[G-SFR-029]** Core - UseActiveWorkspace
THE SYSTEM SHALL `useActiveWorkspace`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : Workspace | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `useActiveWorkspace`

🔵 **[G-SFR-030]** Core - UsePendingCredential
THE SYSTEM SHALL `usePendingCredential`함수  (입력: sessionId: : string)를 통해 usePendingCredential 작업을 수행해야 한다 -> : CredentialRequest | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `usePendingCredential`

🔵 **[G-SFR-031]** Core - UseSessionOptionsFor
THE SYSTEM SHALL `useSessionOptionsFor`함수  (입력: sessionId: : string)를 통해 선택적 값을 반환해야 한다 -> : {
  options: SessionOptions
  setOption: <K extends keyof SessionOptions>(key: K, value: SessionOptions[K]) => void
  setOptions: (updates: SessionOptionUpdates) => void
  toggleUltrathink: () => void
  setPermissionMode: (mode: PermissionMode) => void
  isSafeModeActive: () => boolean
}
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `useSessionOptionsFor`

🔵 **[G-SFR-032]** Core - UseEscapeInterrupt
THE SYSTEM SHALL `useEscapeInterrupt`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : EscapeInterruptContextType
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/EscapeInterruptContext.tsx` - `useEscapeInterrupt`

🔵 **[G-SFR-033]** Core - UseFocusContext
THE SYSTEM SHALL `useFocusContext`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/FocusContext.tsx` - `useFocusContext`

🔵 **[G-SFR-034]** Core - UseModalRegistry
THE SYSTEM SHALL `useModalRegistry`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/ModalContext.tsx` - `useModalRegistry`

🔵 **[G-SFR-035]** Core - UseRegisterModal
THE SYSTEM SHALL `useRegisterModal`함수  (입력: isOpen: : boolean, onClose: : () => void, priority)를 통해 useRegisterModal 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/ModalContext.tsx` - `useRegisterModal`

🔵 **[G-SFR-036]** Core - UseCompensateForStoplight
THE SYSTEM SHALL `useCompensateForStoplight`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/StoplightContext.tsx` - `useCompensateForStoplight`

🔵 **[G-SFR-037]** Core - UseNavigation
THE SYSTEM SHALL `useNavigation`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/contexts/NavigationContext.tsx` - `useNavigation`

🔵 **[G-SFR-038]** Core - UseNavigationState
THE SYSTEM SHALL `useNavigationState`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : NavigationState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/contexts/NavigationContext.tsx` - `useNavigationState`

🔵 **[G-SFR-039]** Core - HandleComplete
THE SYSTEM SHALL `handleComplete`함수  (입력: state: : SessionState, event: : CompleteEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleComplete`

🔵 **[G-SFR-040]** Core - HandleError
THE SYSTEM SHALL `handleError`함수  (입력: state: : SessionState, event: : ErrorEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleError`

🔵 **[G-SFR-041]** Core - HandleTypedError
THE SYSTEM SHALL `handleTypedError`함수  (입력: state: : SessionState, event: : TypedErrorEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleTypedError`

🔵 **[G-SFR-042]** Core - HandleStatus
THE SYSTEM SHALL `handleStatus`함수  (입력: state: : SessionState, event: : StatusEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleStatus`

🔵 **[G-SFR-043]** Core - HandleInfo
THE SYSTEM SHALL `handleInfo`함수  (입력: state: : SessionState, event: : InfoEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleInfo`

🔵 **[G-SFR-044]** Core - HandleInterrupted
THE SYSTEM SHALL `handleInterrupted`함수  (입력: state: : SessionState, event: : InterruptedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleInterrupted`

🔵 **[G-SFR-045]** Core - HandleTitleGenerated
THE SYSTEM SHALL `handleTitleGenerated`함수  (입력: state: : SessionState, event: : TitleGeneratedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleTitleGenerated`

🔵 **[G-SFR-046]** Core - HandleTitleRegenerating
THE SYSTEM SHALL `handleTitleRegenerating`함수  (입력: state: : SessionState, event: : TitleRegeneratingEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleTitleRegenerating`

🔵 **[G-SFR-047]** Core - HandleWorkingDirectoryChanged
THE SYSTEM SHALL `handleWorkingDirectoryChanged`함수  (입력: state: : SessionState, event: : WorkingDirectoryChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleWorkingDirectoryChanged`

🔵 **[G-SFR-048]** Core - HandleSessionModelChanged
THE SYSTEM SHALL `handleSessionModelChanged`함수  (입력: state: : SessionState, event: : SessionModelChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSessionModelChanged`

🔵 **[G-SFR-049]** Core - HandleUserMessage
THE SYSTEM SHALL `handleUserMessage`함수  (입력: state: : SessionState, event: : UserMessageEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleUserMessage`

🔵 **[G-SFR-050]** Core - HandleSourcesChanged
THE SYSTEM SHALL `handleSourcesChanged`함수  (입력: state: : SessionState, event: : SourcesChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSourcesChanged`

🔵 **[G-SFR-051]** Core - HandleLabelsChanged
THE SYSTEM SHALL `handleLabelsChanged`함수  (입력: state: : SessionState, event: : LabelsChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleLabelsChanged`

🔵 **[G-SFR-052]** Core - HandleTodoStateChanged
THE SYSTEM SHALL `handleTodoStateChanged`함수  (입력: state: : SessionState, event: : TodoStateChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleTodoStateChanged`

🔵 **[G-SFR-053]** Core - HandleSessionFlagged
THE SYSTEM SHALL `handleSessionFlagged`함수  (입력: state: : SessionState, _event: : SessionFlaggedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSessionFlagged`

🔵 **[G-SFR-054]** Core - HandleSessionUnflagged
THE SYSTEM SHALL `handleSessionUnflagged`함수  (입력: state: : SessionState, _event: : SessionUnflaggedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSessionUnflagged`

🔵 **[G-SFR-055]** Core - HandleNameChanged
THE SYSTEM SHALL `handleNameChanged`함수  (입력: state: : SessionState, event: : NameChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleNameChanged`

🔵 **[G-SFR-056]** Core - HandleCredentialRequest
THE SYSTEM SHALL `handleCredentialRequest`함수  (입력: state: : SessionState, event: : CredentialRequestEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleCredentialRequest`

🔵 **[G-SFR-057]** Core - HandlePlanSubmitted
THE SYSTEM SHALL `handlePlanSubmitted`함수  (입력: state: : SessionState, event: : PlanSubmittedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handlePlanSubmitted`

🔵 **[G-SFR-058]** Core - HandleSessionShared
THE SYSTEM SHALL `handleSessionShared`함수  (입력: state: : SessionState, event: : SessionSharedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSessionShared`

🔵 **[G-SFR-059]** Core - HandleSessionUnshared
THE SYSTEM SHALL `handleSessionUnshared`함수  (입력: state: : SessionState, _event: : SessionUnsharedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleSessionUnshared`

🔵 **[G-SFR-060]** Core - HandleUsageUpdate
THE SYSTEM SHALL `handleUsageUpdate`함수  (입력: state: : SessionState, event: : UsageUpdateEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleUsageUpdate`

🔵 **[G-SFR-061]** Core - HandleTextDelta
THE SYSTEM SHALL `handleTextDelta`함수  (입력: state: : SessionState, event: : TextDeltaEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/text.ts` - `handleTextDelta`

🔵 **[G-SFR-062]** Core - HandleTextComplete
THE SYSTEM SHALL `handleTextComplete`함수  (입력: state: : SessionState, event: : TextCompleteEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/text.ts` - `handleTextComplete`

🔵 **[G-SFR-063]** Core - HandleToolStart
THE SYSTEM SHALL `handleToolStart`함수  (입력: state: : SessionState, event: : ToolStartEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/tool.ts` - `handleToolStart`

🔵 **[G-SFR-064]** Core - HandleToolResult
THE SYSTEM SHALL `handleToolResult`함수  (입력: state: : SessionState, event: : ToolResultEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/tool.ts` - `handleToolResult`

🔵 **[G-SFR-065]** Core - HandleTaskBackgrounded
THE SYSTEM SHALL `handleTaskBackgrounded`함수  (입력: state: : SessionState, event: : TaskBackgroundedEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/tool.ts` - `handleTaskBackgrounded`

🔵 **[G-SFR-066]** Core - HandleShellBackgrounded
THE SYSTEM SHALL `handleShellBackgrounded`함수  (입력: state: : SessionState, event: : ShellBackgroundedEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/tool.ts` - `handleShellBackgrounded`

🔵 **[G-SFR-067]** Core - HandleTaskProgress
THE SYSTEM SHALL `handleTaskProgress`함수  (입력: state: : SessionState, event: : TaskProgressEvent)를 통해 이벤트를 처리해야 한다 -> : SessionState
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/tool.ts` - `handleTaskProgress`

🔵 **[G-SFR-068]** Core - GenerateMessageId
THE SYSTEM SHALL `generateMessageId`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `generateMessageId`

🔵 **[G-SFR-069]** Core - FindMessageByTurnId
THE SYSTEM SHALL `findMessageByTurnId`함수  (입력: messages: : Message[], turnId: : string | undefined, role: : 'assistant' | 'tool')를 통해 항목을 검색해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `findMessageByTurnId`

🔵 **[G-SFR-070]** Core - FindStreamingMessage
THE SYSTEM SHALL `findStreamingMessage`함수  (입력: messages: : Message[], turnId: : string)를 통해 항목을 검색해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `findStreamingMessage`

🔵 **[G-SFR-071]** Core - FindAssistantMessage
THE SYSTEM SHALL `findAssistantMessage`함수  (입력: messages: : Message[], turnId: : string)를 통해 항목을 검색해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `findAssistantMessage`

🔵 **[G-SFR-072]** Core - FindToolMessage
THE SYSTEM SHALL `findToolMessage`함수  (입력: messages: : Message[], toolUseId: : string)를 통해 항목을 검색해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `findToolMessage`

🔵 **[G-SFR-073]** Core - UpdateMessageAt
THE SYSTEM SHALL `updateMessageAt`함수  (입력: session: : Session, index: : number, updates: : Partial<Message>, updateTimestamp)를 통해 항목을 갱신해야 한다 -> : Session
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `updateMessageAt`

🔵 **[G-SFR-074]** Core - AppendMessage
THE SYSTEM SHALL `appendMessage`함수  (입력: session: : Session, message: : Message, updateTimestamp)를 통해 appendMessage 작업을 수행해야 한다 -> : Session
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `appendMessage`

🔵 **[G-SFR-075]** Core - InsertMessageAt
THE SYSTEM SHALL `insertMessageAt`함수  (입력: session: : Session, index: : number, message: : Message, updateTimestamp)를 통해 새 리소스를 생성해야 한다 -> : Session
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `insertMessageAt`

🔵 **[G-SFR-076]** Core - CreateEmptySession
THE SYSTEM SHALL `createEmptySession`함수  (입력: sessionId: : string, workspaceId: : string, workspaceName: : string)를 통해 새 리소스를 생성해야 한다 -> : Session
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/helpers.ts` - `createEmptySession`

🔵 **[G-SFR-077]** Core - ProcessEvent
THE SYSTEM SHALL `processEvent`함수  (입력: state: : SessionState, event: : AgentEvent)를 통해 처리를 수행해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/processor.ts` - `processEvent`

🔵 **[G-SFR-078]** Core - UseEventProcessor
THE SYSTEM SHALL `useEventProcessor`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseEventProcessorResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/useEventProcessor.ts` - `useEventProcessor`

🔵 **[G-SFR-079]** Core - UseFocusZone
THE SYSTEM SHALL `useFocusZone`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : UseFocusZoneReturn
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/keyboard/useFocusZone.ts` - `useFocusZone`

🔵 **[G-SFR-080]** Core - UseGlobalShortcuts
THE SYSTEM SHALL `useGlobalShortcuts`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/keyboard/useGlobalShortcuts.ts` - `useGlobalShortcuts`

🔵 **[G-SFR-081]** Core - Shortcut
THE SYSTEM SHALL `shortcut`함수  (입력: key: : string, action: : () => void, options: : { cmd?: boolean; shift?: boolean; alt?: boolean; when?: () => boolean })를 통해 shortcut 작업을 수행해야 한다 -> : Shortcut
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/keyboard/useGlobalShortcuts.ts` - `shortcut`

🔵 **[G-SFR-082]** Core - UseRovingTabIndex
THE SYSTEM SHALL `useRovingTabIndex`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : UseRovingTabIndexReturn<T>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/keyboard/useRovingTabIndex.ts` - `useRovingTabIndex`

🔵 **[G-SFR-083]** Core - UseBackgroundTasks
THE SYSTEM SHALL `useBackgroundTasks`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseBackgroundTasksResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useBackgroundTasks.ts` - `useBackgroundTasks`

🔵 **[G-SFR-084]** Core - UseDynamicStack
THE SYSTEM SHALL `useDynamicStack`함수  (입력: options: : { gap?: number; minVisible?: number; reservedStart?: number })를 통해 useDynamicStack 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useDynamicStack.ts` - `useDynamicStack`

🔵 **[G-SFR-085]** Core - UseHorizontalResizeGradient
THE SYSTEM SHALL `useHorizontalResizeGradient`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useHorizontalResizeGradient.ts` - `useHorizontalResizeGradient`

🔵 **[G-SFR-086]** Core - UseLabels
THE SYSTEM SHALL `useLabels`함수  (입력: workspaceId: : string | null)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseLabelsResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useLabels.ts` - `useLabels`

🔵 **[G-SFR-087]** Core - UseLinkInterceptor
THE SYSTEM SHALL `useLinkInterceptor`함수  (입력: options: : LinkInterceptorOptions)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : LinkInterceptorResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useLinkInterceptor.ts` - `useLinkInterceptor`

🔵 **[G-SFR-088]** Core - UseNotifications
THE SYSTEM SHALL `useNotifications`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseNotificationsResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useNotifications.ts` - `useNotifications`

🔵 **[G-SFR-089]** Core - UseOnboarding
THE SYSTEM SHALL `useOnboarding`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : UseOnboardingReturn
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useOnboarding.ts` - `useOnboarding`

🔵 **[G-SFR-090]** Core - UseResizablePanels
THE SYSTEM SHALL `useResizablePanels`함수  (입력: key: : string, defaultSizes: : number[])를 통해 useResizablePanels 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useResizablePanels.ts` - `useResizablePanels`

🔵 **[G-SFR-091]** Core - UseResizeGradient
THE SYSTEM SHALL `useResizeGradient`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useResizeGradient.ts` - `useResizeGradient`

🔵 **[G-SFR-092]** Core - UseSession
THE SYSTEM SHALL `useSession`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useSession.ts` - `useSession`

🔵 **[G-SFR-093]** Core - MergeSessionOptions
THE SYSTEM SHALL `mergeSessionOptions`함수  (입력: current: : SessionOptions | undefined, updates: : SessionOptionUpdates)를 통해 선택적 값을 반환해야 한다 -> : SessionOptions
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useSessionOptions.ts` - `mergeSessionOptions`

🔵 **[G-SFR-094]** Core - UseStatuses
THE SYSTEM SHALL `useStatuses`함수  (입력: workspaceId: : string | null)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseStatusesResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useStatuses.ts` - `useStatuses`

🔵 **[G-SFR-095]** Core - UseTheme
THE SYSTEM SHALL `useTheme`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseThemeResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useTheme.ts` - `useTheme`

🔵 **[G-SFR-096]** Core - UseTurnCardExpansion
THE SYSTEM SHALL `useTurnCardExpansion`함수  (입력: sessionId: : string | undefined)를 통해 useTurnCardExpansion 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useTurnCardExpansion.ts` - `useTurnCardExpansion`

🔵 **[G-SFR-097]** Core - UseUpdateChecker
THE SYSTEM SHALL `useUpdateChecker`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseUpdateCheckerResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useUpdateChecker.ts` - `useUpdateChecker`

🔵 **[G-SFR-098]** Core - UseViews
THE SYSTEM SHALL `useViews`함수  (입력: workspaceId: : string | null)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : UseViewsResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useViews.ts` - `useViews`

🔵 **[G-SFR-099]** Core - UseWindowCloseHandler
THE SYSTEM SHALL `useWindowCloseHandler`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useWindowCloseHandler.ts` - `useWindowCloseHandler`

🔵 **[G-SFR-100]** Core - GetLanguageFromPath
THE SYSTEM SHALL `getLanguageFromPath`함수  (입력: filePath: : string, explicit: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/file-utils.ts` - `getLanguageFromPath`

🔵 **[G-SFR-101]** Core - GetSourceIconSync
THE SYSTEM SHALL `getSourceIconSync`함수  (입력: workspaceId: : string, slug: : string)를 통해 값을 조회해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `getSourceIconSync`

🔵 **[G-SFR-102]** Core - GetSkillIconSync
THE SYSTEM SHALL `getSkillIconSync`함수  (입력: workspaceId: : string, slug: : string)를 통해 값을 조회해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `getSkillIconSync`

🔵 **[G-SFR-103]** Core - ThemeSvgContent
THE SYSTEM SHALL `themeSvgContent`함수  (입력: svgContent: : string, foregroundColor: : string)를 통해 themeSvgContent 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `themeSvgContent`

🔵 **[G-SFR-104]** Core - SvgToThemedDataUrl
THE SYSTEM SHALL `svgToThemedDataUrl`함수  (입력: svgContent: : string, foregroundColor: : string)를 통해 svgToThemedDataUrl 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `svgToThemedDataUrl`

🔵 **[G-SFR-105]** Core - UseEntityIcon
THE SYSTEM SHALL `useEntityIcon`함수  (입력: opts: : UseEntityIconOptions)를 통해 useEntityIcon 작업을 수행해야 한다 -> : ResolvedEntityIcon
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `useEntityIcon`

🔵 **[G-SFR-106]** Core - Get
THE SYSTEM SHALL `get`함수  (입력: key: : StorageKey, fallback: : T, suffix: : string)를 통해 값을 조회해야 한다 -> : T
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/local-storage.ts` - `get`

🔵 **[G-SFR-107]** Core - Set
THE SYSTEM SHALL `set`함수  (입력: key: : StorageKey, value: : T, suffix: : string)를 통해 값을 설정해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/local-storage.ts` - `set`

🔵 **[G-SFR-108]** Core - GetRaw
THE SYSTEM SHALL `getRaw`함수  (입력: key: : StorageKey, suffix: : string)를 통해 값을 조회해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/local-storage.ts` - `getRaw`

🔵 **[G-SFR-109]** Core - SetRaw
THE SYSTEM SHALL `setRaw`함수  (입력: key: : StorageKey, value: : string, suffix: : string)를 통해 값을 설정해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/local-storage.ts` - `setRaw`

🔵 **[G-SFR-110]** Core - GetKeyString
THE SYSTEM SHALL `getKeyString`함수  (입력: key: : StorageKey, suffix: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/local-storage.ts` - `getKeyString`

🔵 **[G-SFR-111]** Core - FindMentionMatches
THE SYSTEM SHALL `findMentionMatches`함수  (입력: text: : string, availableSkillSlugs: : string[], availableSourceSlugs: : string[])를 통해 항목을 검색해야 한다 -> : MentionMatch[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `findMentionMatches`

🔵 **[G-SFR-112]** Core - StripAllMentions
THE SYSTEM SHALL `stripAllMentions`함수  (입력: text: : string)를 통해 stripAllMentions 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `stripAllMentions`

🔵 **[G-SFR-113]** Core - HasMentions
THE SYSTEM SHALL `hasMentions`함수  (입력: text: : string, availableSkillSlugs: : string[], availableSourceSlugs: : string[])를 통해 존재 여부를 확인해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `hasMentions`

🔵 **[G-SFR-114]** Core - StripSkillMentions
THE SYSTEM SHALL `stripSkillMentions`함수  (입력: text: : string)를 통해 stripSkillMentions 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `stripSkillMentions`

🔵 **[G-SFR-115]** Core - ExtractBadges
THE SYSTEM SHALL `extractBadges`함수  (입력: text: : string, skills: : LoadedSkill[], sources: : LoadedSource[], workspaceId: : string)를 통해 extractBadges 작업을 수행해야 한다 -> : ContentBadge[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `extractBadges`

🔵 **[G-SFR-116]** Core - Navigate
THE SYSTEM SHALL `navigate`함수  (입력: route: : Route)를 통해 navigate 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigate.ts` - `navigate`

🔵 **[G-SFR-117]** Core - InitRendererPerf
THE SYSTEM SHALL `initRendererPerf`함수  (입력: isDebug: : boolean)를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/perf.ts` - `initRendererPerf`

🔵 **[G-SFR-118]** Core - StartSessionSwitch
THE SYSTEM SHALL `startSessionSwitch`함수  (입력: sessionId: : string)를 통해 시작을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/perf.ts` - `startSessionSwitch`

🔵 **[G-SFR-119]** Core - MarkSessionSwitch
THE SYSTEM SHALL `markSessionSwitch`함수  (입력: sessionId: : string, markName: : string)를 통해 markSessionSwitch 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/perf.ts` - `markSessionSwitch`

🔵 **[G-SFR-120]** Core - EndSessionSwitch
THE SYSTEM SHALL `endSessionSwitch`함수  (입력: sessionId: : string)를 통해 endSessionSwitch 작업을 수행해야 한다 -> : number | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/perf.ts` - `endSessionSwitch`

🔵 **[G-SFR-121]** Core - ClearMetrics
THE SYSTEM SHALL `clearMetrics`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/perf.ts` - `clearMetrics`

🔵 **[G-SFR-122]** Core - StripSkillMentions
THE SYSTEM SHALL `stripSkillMentions`함수  (입력: text: : string)를 통해 stripSkillMentions 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/skill-mentions.ts` - `stripSkillMentions`

🔵 **[G-SFR-123]** Core - Slugify
THE SYSTEM SHALL `slugify`함수  (입력: str: : string)를 통해 slugify 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/slugify.ts` - `slugify`

🔵 **[G-SFR-124]** Core - IsValidSlug
THE SYSTEM SHALL `isValidSlug`함수  (입력: str: : string)를 통해 isValidSlug 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/slugify.ts` - `isValidSlug`

🔵 **[G-SFR-125]** Core - ApplySmartTypography
THE SYSTEM SHALL `applySmartTypography`함수  (입력: text: : string, cursor: : number)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : SmartTypographyResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/smart-typography.ts` - `applySmartTypography`

🔵 **[G-SFR-126]** Core - CreateNoOpHandler
THE SYSTEM SHALL `createNoOpHandler`함수  (입력: onAction: : () => void)를 통해 새 리소스를 생성해야 한다 -> : (response: T) => void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/adapters/input-adapters.tsx` - `createNoOpHandler`

🔵 **[G-SFR-127]** Core - CreateCircleIcon
THE SYSTEM SHALL `createCircleIcon`함수  (입력: color: : string)를 통해 새 리소스를 생성해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/registry/sample-icons.ts` - `createCircleIcon`

🔵 **[G-SFR-128]** Core - IsCompoundRoute
THE SYSTEM SHALL `isCompoundRoute`함수  (입력: route: : string)를 통해 isCompoundRoute 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `isCompoundRoute`

🔵 **[G-SFR-129]** Core - BuildCompoundRoute
THE SYSTEM SHALL `buildCompoundRoute`함수  (입력: parsed: : ParsedCompoundRoute)를 통해 객체를 구축해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `buildCompoundRoute`

🔵 **[G-SFR-130]** Core - BuildRouteFromNavigationState
THE SYSTEM SHALL `buildRouteFromNavigationState`함수  (입력: state: : NavigationState)를 통해 객체를 구축해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `buildRouteFromNavigationState`

🔵 **[G-SFR-131]** Core - BuildRightSidebarParam
THE SYSTEM SHALL `buildRightSidebarParam`함수  (입력: panel: : RightSidebarPanel)를 통해 객체를 구축해야 한다 -> : string | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `buildRightSidebarParam`

🔵 **[G-SFR-132]** Core - BuildUrlWithState
THE SYSTEM SHALL `buildUrlWithState`함수  (입력: navState: : NavigationState)를 통해 객체를 구축해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `buildUrlWithState`

🔵 **[G-SFR-133]** Core - GenerateMessageId
THE SYSTEM SHALL `generateMessageId`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `generateMessageId`

🔵 **[G-SFR-134]** Core - MkCanvas
THE SYSTEM SHALL `mkCanvas`함수  (입력: x: : number, y: : number)를 통해 mkCanvas 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `mkCanvas`

🔵 **[G-SFR-135]** Core - CopyCanvas
THE SYSTEM SHALL `copyCanvas`함수  (입력: source: : Canvas)를 통해 copyCanvas 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `copyCanvas`

🔵 **[G-SFR-136]** Core - IncreaseSize
THE SYSTEM SHALL `increaseSize`함수  (입력: canvas: : Canvas, newX: : number, newY: : number)를 통해 increaseSize 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `increaseSize`

🔵 **[G-SFR-137]** Core - IsJunctionChar
THE SYSTEM SHALL `isJunctionChar`함수  (입력: c: : string)를 통해 isJunctionChar 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `isJunctionChar`

🔵 **[G-SFR-138]** Core - MergeJunctions
THE SYSTEM SHALL `mergeJunctions`함수  (입력: c1: : string, c2: : string)를 통해 mergeJunctions 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `mergeJunctions`

🔵 **[G-SFR-139]** Core - MergeCanvases
THE SYSTEM SHALL `mergeCanvases`함수  (입력: base: : Canvas, offset: : DrawingCoord, useAscii: : boolean)를 통해 mergeCanvases 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `mergeCanvases`

🔵 **[G-SFR-140]** Core - CanvasToString
THE SYSTEM SHALL `canvasToString`함수  (입력: canvas: : Canvas)를 통해 가능 여부를 확인해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `canvasToString`

🔵 **[G-SFR-141]** Core - FlipCanvasVertically
THE SYSTEM SHALL `flipCanvasVertically`함수  (입력: canvas: : Canvas)를 통해 flipCanvasVertically 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `flipCanvasVertically`

🔵 **[G-SFR-142]** Core - DrawText
THE SYSTEM SHALL `drawText`함수  (입력: canvas: : Canvas, start: : DrawingCoord, text: : string)를 통해 drawText 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `drawText`

🔵 **[G-SFR-143]** Core - SetCanvasSizeToGrid
THE SYSTEM SHALL `setCanvasSizeToGrid`함수  (입력: canvas: : Canvas, columnWidth: : Map<number, number>, rowHeight: : Map<number, number>)를 통해 값을 설정해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/canvas.ts` - `setCanvasSizeToGrid`

🔵 **[G-SFR-144]** Core - RenderClassAscii
THE SYSTEM SHALL `renderClassAscii`함수  (입력: text: : string, config: : AsciiConfig)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/class-diagram.ts` - `renderClassAscii`

🔵 **[G-SFR-145]** Core - DrawBox
THE SYSTEM SHALL `drawBox`함수  (입력: node: : AsciiNode, graph: : AsciiGraph)를 통해 drawBox 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawBox`

🔵 **[G-SFR-146]** Core - DrawMultiBox
THE SYSTEM SHALL `drawMultiBox`함수  (입력: sections: : string[][], useAscii: : boolean, padding: : number)를 통해 drawMultiBox 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawMultiBox`

🔵 **[G-SFR-147]** Core - DrawLine
THE SYSTEM SHALL `drawLine`함수  (입력: canvas: : Canvas, from: : DrawingCoord, to: : DrawingCoord, offsetFrom: : number, offsetTo: : number, useAscii: : boolean)를 통해 drawLine 작업을 수행해야 한다 -> : DrawingCoord[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawLine`

🔵 **[G-SFR-148]** Core - DrawArrow
THE SYSTEM SHALL `drawArrow`함수  (입력: graph: : AsciiGraph, edge: : AsciiEdge)를 통해 drawArrow 작업을 수행해야 한다 -> : [Canvas, Canvas, Canvas, Canvas, Canvas]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawArrow`

🔵 **[G-SFR-149]** Core - DrawSubgraphBox
THE SYSTEM SHALL `drawSubgraphBox`함수  (입력: sg: : AsciiSubgraph, graph: : AsciiGraph)를 통해 drawSubgraphBox 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawSubgraphBox`

🔵 **[G-SFR-150]** Core - DrawSubgraphLabel
THE SYSTEM SHALL `drawSubgraphLabel`함수  (입력: sg: : AsciiSubgraph, graph: : AsciiGraph)를 통해 drawSubgraphLabel 작업을 수행해야 한다 -> : [Canvas, DrawingCoord]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawSubgraphLabel`

🔵 **[G-SFR-151]** Core - DrawGraph
THE SYSTEM SHALL `drawGraph`함수  (입력: graph: : AsciiGraph)를 통해 drawGraph 작업을 수행해야 한다 -> : Canvas
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/draw.ts` - `drawGraph`

🔵 **[G-SFR-152]** Core - DirEquals
THE SYSTEM SHALL `dirEquals`함수  (입력: a: : Direction, b: : Direction)를 통해 dirEquals 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/edge-routing.ts` - `dirEquals`

🔵 **[G-SFR-153]** Core - DetermineDirection
THE SYSTEM SHALL `determineDirection`함수  (입력: from: : { x: number; y: number }, to: : { x: number; y: number })를 통해 determineDirection 작업을 수행해야 한다 -> : Direction
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/edge-routing.ts` - `determineDirection`

🔵 **[G-SFR-154]** Core - DetermineStartAndEndDir
THE SYSTEM SHALL `determineStartAndEndDir`함수  (입력: edge: : AsciiEdge, graphDirection: : string)를 통해 determineStartAndEndDir 작업을 수행해야 한다 -> : [Direction, Direction, Direction, Direction]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/edge-routing.ts` - `determineStartAndEndDir`

🔵 **[G-SFR-155]** Core - DeterminePath
THE SYSTEM SHALL `determinePath`함수  (입력: graph: : AsciiGraph, edge: : AsciiEdge)를 통해 determinePath 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/edge-routing.ts` - `determinePath`

🔵 **[G-SFR-156]** Core - DetermineLabelLine
THE SYSTEM SHALL `determineLabelLine`함수  (입력: graph: : AsciiGraph, edge: : AsciiEdge)를 통해 determineLabelLine 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/edge-routing.ts` - `determineLabelLine`

🔵 **[G-SFR-157]** Core - RenderErAscii
THE SYSTEM SHALL `renderErAscii`함수  (입력: text: : string, config: : AsciiConfig)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/er-diagram.ts` - `renderErAscii`

🔵 **[G-SFR-158]** Core - GridToDrawingCoord
THE SYSTEM SHALL `gridToDrawingCoord`함수  (입력: graph: : AsciiGraph, c: : GridCoord, dir: : Direction)를 통해 gridToDrawingCoord 작업을 수행해야 한다 -> : DrawingCoord
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `gridToDrawingCoord`

🔵 **[G-SFR-159]** Core - LineToDrawing
THE SYSTEM SHALL `lineToDrawing`함수  (입력: graph: : AsciiGraph, line: : GridCoord[])를 통해 lineToDrawing 작업을 수행해야 한다 -> : DrawingCoord[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `lineToDrawing`

🔵 **[G-SFR-160]** Core - ReserveSpotInGrid
THE SYSTEM SHALL `reserveSpotInGrid`함수  (입력: graph: : AsciiGraph, node: : AsciiNode, requested: : GridCoord)를 통해 reserveSpotInGrid 작업을 수행해야 한다 -> : GridCoord
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `reserveSpotInGrid`

🔵 **[G-SFR-161]** Core - IncreaseGridSizeForPath
THE SYSTEM SHALL `increaseGridSizeForPath`함수  (입력: graph: : AsciiGraph, path: : GridCoord[])를 통해 increaseGridSizeForPath 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `increaseGridSizeForPath`

🔵 **[G-SFR-162]** Core - CalculateSubgraphBoundingBoxes
THE SYSTEM SHALL `calculateSubgraphBoundingBoxes`함수  (입력: graph: : AsciiGraph)를 통해 값을 계산해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `calculateSubgraphBoundingBoxes`

🔵 **[G-SFR-163]** Core - OffsetDrawingForSubgraphs
THE SYSTEM SHALL `offsetDrawingForSubgraphs`함수  (입력: graph: : AsciiGraph)를 통해 offsetDrawingForSubgraphs 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `offsetDrawingForSubgraphs`

🔵 **[G-SFR-164]** Core - CreateMapping
THE SYSTEM SHALL `createMapping`함수  (입력: graph: : AsciiGraph)를 통해 새 리소스를 생성해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/grid.ts` - `createMapping`

🔵 **[G-SFR-165]** Core - RenderMermaidAscii
THE SYSTEM SHALL `renderMermaidAscii`함수  (입력: text: : string, options: : AsciiRenderOptions)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/index.ts` - `renderMermaidAscii`

🔵 **[G-SFR-166]** Core - Heuristic
THE SYSTEM SHALL `heuristic`함수  (입력: a: : GridCoord, b: : GridCoord)를 통해 heuristic 작업을 수행해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/pathfinder.ts` - `heuristic`

🔵 **[G-SFR-167]** Core - GetPath
THE SYSTEM SHALL `getPath`함수  (입력: grid: : Map<string, AsciiNode>, from: : GridCoord, to: : GridCoord)를 통해 값을 조회해야 한다 -> : GridCoord[] | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/pathfinder.ts` - `getPath`

🔵 **[G-SFR-168]** Core - MergePath
THE SYSTEM SHALL `mergePath`함수  (입력: path: : GridCoord[])를 통해 mergePath 작업을 수행해야 한다 -> : GridCoord[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/pathfinder.ts` - `mergePath`

🔵 **[G-SFR-169]** Core - RenderSequenceAscii
THE SYSTEM SHALL `renderSequenceAscii`함수  (입력: text: : string, config: : AsciiConfig)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/sequence.ts` - `renderSequenceAscii`

🔵 **[G-SFR-170]** Core - GridCoordEquals
THE SYSTEM SHALL `gridCoordEquals`함수  (입력: a: : GridCoord, b: : GridCoord)를 통해 gridCoordEquals 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `gridCoordEquals`

🔵 **[G-SFR-171]** Core - DrawingCoordEquals
THE SYSTEM SHALL `drawingCoordEquals`함수  (입력: a: : DrawingCoord, b: : DrawingCoord)를 통해 drawingCoordEquals 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `drawingCoordEquals`

🔵 **[G-SFR-172]** Core - GridCoordDirection
THE SYSTEM SHALL `gridCoordDirection`함수  (입력: c: : GridCoord, dir: : Direction)를 통해 gridCoordDirection 작업을 수행해야 한다 -> : GridCoord
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `gridCoordDirection`

🔵 **[G-SFR-173]** Core - GridKey
THE SYSTEM SHALL `gridKey`함수  (입력: c: : GridCoord)를 통해 gridKey 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `gridKey`

🔵 **[G-SFR-174]** Core - LayoutClassDiagram
THE SYSTEM SHALL `layoutClassDiagram`함수  (입력: diagram: : ClassDiagram, _options: : RenderOptions)를 통해 layoutClassDiagram 작업을 수행해야 한다 -> : Promise<PositionedClassDiagram>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/layout.ts` - `layoutClassDiagram`

🔵 **[G-SFR-175]** Core - MemberToString
THE SYSTEM SHALL `memberToString`함수  (입력: m: : ClassMember)를 통해 memberToString 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/layout.ts` - `memberToString`

🔵 **[G-SFR-176]** Core - RenderClassSvg
THE SYSTEM SHALL `renderClassSvg`함수  (입력: diagram: : PositionedClassDiagram, colors: : DiagramColors, font: : string, transparent: : boolean)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/renderer.ts` - `renderClassSvg`

🔵 **[G-SFR-177]** Core - CenterToTopLeft
THE SYSTEM SHALL `centerToTopLeft`함수  (입력: cx: : number, cy: : number, width: : number, height: : number)를 통해 centerToTopLeft 작업을 수행해야 한다 -> : Point
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `centerToTopLeft`

🔵 **[G-SFR-178]** Core - ClipToDiamondBoundary
THE SYSTEM SHALL `clipToDiamondBoundary`함수  (입력: point: : Point, cx: : number, cy: : number, hw: : number, hh: : number)를 통해 clipToDiamondBoundary 작업을 수행해야 한다 -> : Point
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `clipToDiamondBoundary`

🔵 **[G-SFR-179]** Core - ClipToCircleBoundary
THE SYSTEM SHALL `clipToCircleBoundary`함수  (입력: point: : Point, cx: : number, cy: : number, r: : number)를 통해 clipToCircleBoundary 작업을 수행해야 한다 -> : Point
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `clipToCircleBoundary`

🔵 **[G-SFR-180]** Core - SnapToOrthogonal
THE SYSTEM SHALL `snapToOrthogonal`함수  (입력: points: : Point[], verticalFirst)를 통해 snapToOrthogonal 작업을 수행해야 한다 -> : Point[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `snapToOrthogonal`

🔵 **[G-SFR-181]** Core - LayoutErDiagram
THE SYSTEM SHALL `layoutErDiagram`함수  (입력: diagram: : ErDiagram, _options: : RenderOptions)를 통해 layoutErDiagram 작업을 수행해야 한다 -> : Promise<PositionedErDiagram>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/layout.ts` - `layoutErDiagram`

🔵 **[G-SFR-182]** Core - RenderErSvg
THE SYSTEM SHALL `renderErSvg`함수  (입력: diagram: : PositionedErDiagram, colors: : DiagramColors, font: : string, transparent: : boolean)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/renderer.ts` - `renderErSvg`

🔵 **[G-SFR-183]** Core - RenderMermaid
THE SYSTEM SHALL `renderMermaid`함수  (입력: text: : string, options: : RenderOptions)를 통해 렌더링을 수행해야 한다 -> : Promise<string>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/index.ts` - `renderMermaid`

🔵 **[G-SFR-184]** Core - LayoutGraph
THE SYSTEM SHALL `layoutGraph`함수  (입력: graph: : MermaidGraph, options: : RenderOptions)를 통해 layoutGraph 작업을 수행해야 한다 -> : Promise<PositionedGraph>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/layout.ts` - `layoutGraph`

🔵 **[G-SFR-185]** Core - RenderSvg
THE SYSTEM SHALL `renderSvg`함수  (입력: graph: : PositionedGraph, colors: : DiagramColors, font: : string, transparent: : boolean)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/renderer.ts` - `renderSvg`

🔵 **[G-SFR-186]** Core - LayoutSequenceDiagram
THE SYSTEM SHALL `layoutSequenceDiagram`함수  (입력: diagram: : SequenceDiagram, _options: : RenderOptions)를 통해 layoutSequenceDiagram 작업을 수행해야 한다 -> : PositionedSequenceDiagram
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/layout.ts` - `layoutSequenceDiagram`

🔵 **[G-SFR-187]** Core - RenderSequenceSvg
THE SYSTEM SHALL `renderSequenceSvg`함수  (입력: diagram: : PositionedSequenceDiagram, colors: : DiagramColors, font: : string, transparent: : boolean)를 통해 렌더링을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/renderer.ts` - `renderSequenceSvg`

🔵 **[G-SFR-188]** Core - EstimateTextWidth
THE SYSTEM SHALL `estimateTextWidth`함수  (입력: text: : string, fontSize: : number, fontWeight: : number)를 통해 estimateTextWidth 작업을 수행해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/styles.ts` - `estimateTextWidth`

🔵 **[G-SFR-189]** Core - EstimateMonoTextWidth
THE SYSTEM SHALL `estimateMonoTextWidth`함수  (입력: text: : string, fontSize: : number)를 통해 estimateMonoTextWidth 작업을 수행해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/styles.ts` - `estimateMonoTextWidth`

🔵 **[G-SFR-190]** Core - BuildStyleBlock
THE SYSTEM SHALL `buildStyleBlock`함수  (입력: font: : string, hasMonoFont: : boolean)를 통해 객체를 구축해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/theme.ts` - `buildStyleBlock`

🔵 **[G-SFR-191]** Core - SvgOpenTag
THE SYSTEM SHALL `svgOpenTag`함수  (입력: width: : number, height: : number, colors: : DiagramColors, transparent: : boolean)를 통해 svgOpenTag 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/theme.ts` - `svgOpenTag`

🔵 **[G-SFR-192]** Core - RunErrorDiagnostics
THE SYSTEM SHALL `runErrorDiagnostics`함수  (입력: config: : DiagnosticConfig)를 통해 동작을 실행해야 한다 -> : Promise<DiagnosticResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/diagnostics.ts` - `runErrorDiagnostics`

🔵 **[G-SFR-193]** Core - IsBillingError
THE SYSTEM SHALL `isBillingError`함수  (입력: error: : AgentError)를 통해 isBillingError 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/errors.ts` - `isBillingError`

🔵 **[G-SFR-194]** Core - CanAutoRetry
THE SYSTEM SHALL `canAutoRetry`함수  (입력: error: : AgentError)를 통해 가능 여부를 확인해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/errors.ts` - `canAutoRetry`

🔵 **[G-SFR-195]** Core - IsSDKErrorText
THE SYSTEM SHALL `isSDKErrorText`함수  (입력: text: : string)를 통해 isSDKErrorText 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/errors.ts` - `isSDKErrorText`

🔵 **[G-SFR-196]** Core - SubscribeModeChanges
THE SYSTEM SHALL `subscribeModeChanges`함수  (입력: sessionId: : string, callback: : () => void)를 통해 subscribeModeChanges 작업을 수행해야 한다 -> : () => void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `subscribeModeChanges`

🔵 **[G-SFR-197]** Core - InitializeModeState
THE SYSTEM SHALL `initializeModeState`함수  (입력: sessionId: : string, initialMode: : PermissionMode | { permissionMode?: PermissionMode }, callbacks: : ModeCallbacks)를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `initializeModeState`

🔵 **[G-SFR-198]** Core - CleanupModeState
THE SYSTEM SHALL `cleanupModeState`함수  (입력: sessionId: : string)를 통해 cleanupModeState 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `cleanupModeState`

🔵 **[G-SFR-199]** Core - GetBashRejectionReason
THE SYSTEM SHALL `getBashRejectionReason`함수  (입력: command: : string, config: : ToolCheckConfig)를 통해 값을 조회해야 한다 -> : BashRejectionReason | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `getBashRejectionReason`

🔵 **[G-SFR-200]** Core - IsReadOnlyBashCommandWithConfig
THE SYSTEM SHALL `isReadOnlyBashCommandWithConfig`함수  (입력: command: : string, config: : ToolCheckConfig)를 통해 isReadOnlyBashCommandWithConfig 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `isReadOnlyBashCommandWithConfig`

🔵 **[G-SFR-201]** Core - IsReadOnlyBashCommand
THE SYSTEM SHALL `isReadOnlyBashCommand`함수  (입력: command: : string)를 통해 isReadOnlyBashCommand 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `isReadOnlyBashCommand`

🔵 **[G-SFR-202]** Core - ShouldAllowToolInMode
THE SYSTEM SHALL `shouldAllowToolInMode`함수  (입력: toolName: : string, toolInput: : unknown, mode: : PermissionMode, options: : {
    plansFolderPath?: string;
    permissionsContext?: PermissionsContext;
  })를 통해 필요 여부를 확인해야 한다 -> : ToolCheckResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `shouldAllowToolInMode`

🔵 **[G-SFR-203]** Core - BlockWithReason
THE SYSTEM SHALL `blockWithReason`함수  (입력: reason: : string)를 통해 blockWithReason 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `blockWithReason`

🔵 **[G-SFR-204]** Core - ResetClaudeConfigCheck
THE SYSTEM SHALL `resetClaudeConfigCheck`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/options.ts` - `resetClaudeConfigCheck`

🔵 **[G-SFR-205]** Core - CreatePlan
THE SYSTEM SHALL `createPlan`함수  (입력: title: : string, context: : string)를 통해 새 리소스를 생성해야 한다 -> : Plan
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `createPlan`

🔵 **[G-SFR-206]** Core - CreatePlanStep
THE SYSTEM SHALL `createPlanStep`함수  (입력: description: : string, details: : string)를 통해 새 리소스를 생성해야 한다 -> : PlanStep
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `createPlanStep`

🔵 **[G-SFR-207]** Core - UpdatePlanState
THE SYSTEM SHALL `updatePlanState`함수  (입력: plan: : Plan, state: : PlanState)를 통해 항목을 갱신해야 한다 -> : Plan
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `updatePlanState`

🔵 **[G-SFR-208]** Core - RegisterSessionScopedToolCallbacks
THE SYSTEM SHALL `registerSessionScopedToolCallbacks`함수  (입력: sessionId: : string, callbacks: : SessionScopedToolCallbacks)를 통해 registerSessionScopedToolCallbacks 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `registerSessionScopedToolCallbacks`

🔵 **[G-SFR-209]** Core - UnregisterSessionScopedToolCallbacks
THE SYSTEM SHALL `unregisterSessionScopedToolCallbacks`함수  (입력: sessionId: : string)를 통해 unregisterSessionScopedToolCallbacks 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `unregisterSessionScopedToolCallbacks`

🔵 **[G-SFR-210]** Core - ClearPlanFileState
THE SYSTEM SHALL `clearPlanFileState`함수  (입력: sessionId: : string)를 통해 clearPlanFileState 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `clearPlanFileState`

🔵 **[G-SFR-211]** Core - CreateSubmitPlanTool
THE SYSTEM SHALL `createSubmitPlanTool`함수  (입력: sessionId: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createSubmitPlanTool`

🔵 **[G-SFR-212]** Core - CreateConfigValidateTool
THE SYSTEM SHALL `createConfigValidateTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createConfigValidateTool`

🔵 **[G-SFR-213]** Core - CreateSkillValidateTool
THE SYSTEM SHALL `createSkillValidateTool`함수  (입력: sessionId: : string, workspaceRoot: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createSkillValidateTool`

🔵 **[G-SFR-214]** Core - CreateSourceTestTool
THE SYSTEM SHALL `createSourceTestTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createSourceTestTool`

🔵 **[G-SFR-215]** Core - CreateCredentialPromptTool
THE SYSTEM SHALL `createCredentialPromptTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createCredentialPromptTool`

🔵 **[G-SFR-216]** Core - GetSessionScopedTools
THE SYSTEM SHALL `getSessionScopedTools`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 값을 조회해야 한다 -> : ReturnType<typeof createSdkMcpServer>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `getSessionScopedTools`

🔵 **[G-SFR-217]** Core - CleanupSessionScopedTools
THE SYSTEM SHALL `cleanupSessionScopedTools`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 cleanupSessionScopedTools 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `cleanupSessionScopedTools`

🔵 **[G-SFR-218]** Core - GetSessionPlansDir
THE SYSTEM SHALL `getSessionPlansDir`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `getSessionPlansDir`

🔵 **[G-SFR-219]** Core - IsPathInPlansDir
THE SYSTEM SHALL `isPathInPlansDir`함수  (입력: filePath: : string, workspaceRootPath: : string, sessionId: : string)를 통해 isPathInPlansDir 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `isPathInPlansDir`

🔵 **[G-SFR-220]** Core - IsValidThinkingLevel
THE SYSTEM SHALL `isValidThinkingLevel`함수  (입력: value: : unknown)를 통해 isValidThinkingLevel 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/thinking-levels.ts` - `isValidThinkingLevel`

🔵 **[G-SFR-221]** Core - ExtractToolStarts
THE SYSTEM SHALL `extractToolStarts`함수  (입력: contentBlocks: : ContentBlock[], sdkParentToolUseId: : string | null, toolIndex: : ToolIndex, emittedToolStartIds: : Set<string>, turnId: : string, activeParentTools: : Set<string>)를 통해 extractToolStarts 작업을 수행해야 한다 -> : AgentEvent[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `extractToolStarts`

🔵 **[G-SFR-222]** Core - ExtractToolResults
THE SYSTEM SHALL `extractToolResults`함수  (입력: contentBlocks: : ContentBlock[], sdkParentToolUseId: : string | null, toolUseResultValue: : unknown, toolIndex: : ToolIndex, turnId: : string)를 통해 extractToolResults 작업을 수행해야 한다 -> : AgentEvent[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `extractToolResults`

🔵 **[G-SFR-223]** Core - SerializeResult
THE SYSTEM SHALL `serializeResult`함수  (입력: value: : unknown)를 통해 serializeResult 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `serializeResult`

🔵 **[G-SFR-224]** Core - IsToolResultError
THE SYSTEM SHALL `isToolResultError`함수  (입력: result: : unknown)를 통해 isToolResultError 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `isToolResultError`

🔵 **[G-SFR-225]** Core - GenerateCallbackPage
THE SYSTEM SHALL `generateCallbackPage`함수  (입력: options: : {
  title: string;
  isSuccess: boolean;
  errorDetail?: string;
  appType?: AppType;
  deeplinkUrl?: string;
})를 통해 generateCallbackPage 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/callback-page.ts` - `generateCallbackPage`

🔵 **[G-SFR-226]** Core - CreateCallbackServer
THE SYSTEM SHALL `createCallbackServer`함수  (입력: options: : CreateCallbackServerOptions)를 통해 새 리소스를 생성해야 한다 -> : Promise<CallbackServer>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/callback-server.ts` - `createCallbackServer`

🔵 **[G-SFR-227]** Core - ExchangeClaudeCode
THE SYSTEM SHALL `exchangeClaudeCode`함수  (입력: authorizationCode: : string, onStatus: : (message: string) => void)를 통해 exchangeClaudeCode 작업을 수행해야 한다 -> : Promise<ClaudeTokens>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `exchangeClaudeCode`

🔵 **[G-SFR-228]** Core - GeneratePKCE
THE SYSTEM SHALL `generatePKCE`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : PKCEChallenge
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/pkce.ts` - `generatePKCE`

🔵 **[G-SFR-229]** Core - GenerateState
THE SYSTEM SHALL `generateState`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/pkce.ts` - `generateState`

🔵 **[G-SFR-230]** Core - ResetRefreshMutex
THE SYSTEM SHALL `_resetRefreshMutex`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `_resetRefreshMutex`

🔵 **[G-SFR-231]** Core - MigrateColorValue
THE SYSTEM SHALL `migrateColorValue`함수  (입력: oldColor: : unknown)를 통해 migrateColorValue 작업을 수행해야 한다 -> : { migrated: EntityColor; changed: boolean } | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/migrate.ts` - `migrateColorValue`

🔵 **[G-SFR-232]** Core - MigrateStatusColors
THE SYSTEM SHALL `migrateStatusColors`함수  (입력: config: : { statuses: Array<{ color?: unknown }> })를 통해 migrateStatusColors 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/migrate.ts` - `migrateStatusColors`

🔵 **[G-SFR-233]** Core - MigrateLabelColors
THE SYSTEM SHALL `migrateLabelColors`함수  (입력: config: : { labels: Array<{ color?: unknown; children?: any[] }> })를 통해 migrateLabelColors 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/migrate.ts` - `migrateLabelColors`

🔵 **[G-SFR-234]** Core - ResolveEntityColor
THE SYSTEM SHALL `resolveEntityColor`함수  (입력: color: : EntityColor, isDark: : boolean)를 통해 resolveEntityColor 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/resolve.ts` - `resolveEntityColor`

🔵 **[G-SFR-235]** Core - IsSystemColorName
THE SYSTEM SHALL `isSystemColorName`함수  (입력: value: : string)를 통해 isSystemColorName 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/resolve.ts` - `isSystemColorName`

🔵 **[G-SFR-236]** Core - IsSystemColor
THE SYSTEM SHALL `isSystemColor`함수  (입력: color: : EntityColor)를 통해 isSystemColor 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/resolve.ts` - `isSystemColor`

🔵 **[G-SFR-237]** Core - DeriveDarkVariant
THE SYSTEM SHALL `deriveDarkVariant`함수  (입력: lightColor: : string)를 통해 deriveDarkVariant 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/resolve.ts` - `deriveDarkVariant`

🔵 **[G-SFR-238]** Core - IsValidCSSColor
THE SYSTEM SHALL `isValidCSSColor`함수  (입력: value: : string)를 통해 isValidCSSColor 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/validate.ts` - `isValidCSSColor`

🔵 **[G-SFR-239]** Core - IsValidSystemColor
THE SYSTEM SHALL `isValidSystemColor`함수  (입력: value: : string)를 통해 isValidSystemColor 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/validate.ts` - `isValidSystemColor`

🔵 **[G-SFR-240]** Core - IsValidEntityColor
THE SYSTEM SHALL `isValidEntityColor`함수  (입력: value: : unknown)를 통해 isValidEntityColor 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/validate.ts` - `isValidEntityColor`

🔵 **[G-SFR-241]** Core - IsOpusModel
THE SYSTEM SHALL `isOpusModel`함수  (입력: modelId: : string)를 통해 isOpusModel 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/models.ts` - `isOpusModel`

🔵 **[G-SFR-242]** Core - IsClaudeModel
THE SYSTEM SHALL `isClaudeModel`함수  (입력: modelId: : string)를 통해 isClaudeModel 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/models.ts` - `isClaudeModel`

🔵 **[G-SFR-243]** Core - UpdatePreferences
THE SYSTEM SHALL `updatePreferences`함수  (입력: updates: : Partial<UserPreferences>)를 통해 항목을 갱신해야 한다 -> : UserPreferences
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `updatePreferences`

🔵 **[G-SFR-244]** Core - FormatPreferencesForPrompt
THE SYSTEM SHALL `formatPreferencesForPrompt`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `formatPreferencesForPrompt`

🔵 **[G-SFR-245]** Core - FormatPreferencesDisplay
THE SYSTEM SHALL `formatPreferencesDisplay`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `formatPreferencesDisplay`

🔵 **[G-SFR-246]** Core - EnsureConfigDefaults
THE SYSTEM SHALL `ensureConfigDefaults`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `ensureConfigDefaults`

🔵 **[G-SFR-247]** Core - EnsureConfigDir
THE SYSTEM SHALL `ensureConfigDir`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `ensureConfigDir`

🔵 **[G-SFR-248]** Core - ClearAllConfig
THE SYSTEM SHALL `clearAllConfig`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `clearAllConfig`

🔵 **[G-SFR-249]** Core - GenerateWorkspaceId
THE SYSTEM SHALL `generateWorkspaceId`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `generateWorkspaceId`

🔵 **[G-SFR-250]** Core - FindWorkspaceIcon
THE SYSTEM SHALL `findWorkspaceIcon`함수  (입력: rootPath: : string)를 통해 항목을 검색해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `findWorkspaceIcon`

🔵 **[G-SFR-251]** Core - SwitchWorkspaceAtomic
THE SYSTEM SHALL `switchWorkspaceAtomic`함수  (입력: workspaceId: : string)를 통해 switchWorkspaceAtomic 작업을 수행해야 한다 -> : Promise<{ workspace: Workspace; session: SessionConfig } | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `switchWorkspaceAtomic`

🔵 **[G-SFR-252]** Core - SyncWorkspaces
THE SYSTEM SHALL `syncWorkspaces`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `syncWorkspaces`

🔵 **[G-SFR-253]** Core - ClearWorkspaceConversation
THE SYSTEM SHALL `clearWorkspaceConversation`함수  (입력: workspaceId: : string)를 통해 clearWorkspaceConversation 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `clearWorkspaceConversation`

🔵 **[G-SFR-254]** Core - ClearWorkspacePlan
THE SYSTEM SHALL `clearWorkspacePlan`함수  (입력: workspaceId: : string)를 통해 clearWorkspacePlan 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `clearWorkspacePlan`

🔵 **[G-SFR-255]** Core - DeleteSessionDraft
THE SYSTEM SHALL `deleteSessionDraft`함수  (입력: sessionId: : string)를 통해 항목을 삭제해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `deleteSessionDraft`

🔵 **[G-SFR-256]** Core - EnsurePresetThemes
THE SYSTEM SHALL `ensurePresetThemes`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `ensurePresetThemes`

🔵 **[G-SFR-257]** Core - ResetPresetTheme
THE SYSTEM SHALL `resetPresetTheme`함수  (입력: id: : string)를 통해 resetPresetTheme 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `resetPresetTheme`

🔵 **[G-SFR-258]** Core - ClearDismissedUpdateVersion
THE SYSTEM SHALL `clearDismissedUpdateVersion`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `clearDismissedUpdateVersion`

🔵 **[G-SFR-259]** Core - ResolveModelId
THE SYSTEM SHALL `resolveModelId`함수  (입력: defaultModelId: : string)를 통해 resolveModelId 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `resolveModelId`

🔵 **[G-SFR-260]** Core - EnsureToolIcons
THE SYSTEM SHALL `ensureToolIcons`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `ensureToolIcons`

🔵 **[G-SFR-261]** Core - ResolveTheme
THE SYSTEM SHALL `resolveTheme`함수  (입력: app: : ThemeOverrides)를 통해 resolveTheme 작업을 수행해야 한다 -> : ThemeOverrides
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `resolveTheme`

🔵 **[G-SFR-262]** Core - ThemeToCSS
THE SYSTEM SHALL `themeToCSS`함수  (입력: theme: : ThemeOverrides, isDark: : boolean)를 통해 themeToCSS 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `themeToCSS`

🔵 **[G-SFR-263]** Core - GetShikiTheme
THE SYSTEM SHALL `getShikiTheme`함수  (입력: shikiConfig: : ShikiThemeConfig | undefined, isDark: : boolean)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `getShikiTheme`

🔵 **[G-SFR-264]** Core - ValidateConfig
THE SYSTEM SHALL `validateConfig`함수 를 통해 유효성을 검증해야 한다 -> : ValidationResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `validateConfig`

🔵 **[G-SFR-265]** Core - ValidatePreferences
THE SYSTEM SHALL `validatePreferences`함수 를 통해 유효성을 검증해야 한다 -> : ValidationResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `validatePreferences`

🔵 **[G-SFR-266]** Core - ValidateToolIcons
THE SYSTEM SHALL `validateToolIcons`함수 를 통해 유효성을 검증해야 한다 -> : ValidationResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `validateToolIcons`

🔵 **[G-SFR-267]** Core - DetectConfigFileType
THE SYSTEM SHALL `detectConfigFileType`함수  (입력: filePath: : string, workspaceRootPath: : string)를 통해 detectConfigFileType 작업을 수행해야 한다 -> : ConfigFileDetection | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `detectConfigFileType`

🔵 **[G-SFR-268]** Core - DetectAppConfigFileType
THE SYSTEM SHALL `detectAppConfigFileType`함수  (입력: filePath: : string)를 통해 detectAppConfigFileType 작업을 수행해야 한다 -> : ConfigFileDetection | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `detectAppConfigFileType`

🔵 **[G-SFR-269]** Core - CreateConfigWatcher
THE SYSTEM SHALL `createConfigWatcher`함수  (입력: workspaceId: : string, callbacks: : ConfigWatcherCallbacks)를 통해 새 리소스를 생성해야 한다 -> : ConfigWatcher
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/watcher.ts` - `createConfigWatcher`

🔵 **[G-SFR-270]** Core - CredentialIdToAccount
THE SYSTEM SHALL `credentialIdToAccount`함수  (입력: id: : CredentialId)를 통해 credentialIdToAccount 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/types.ts` - `credentialIdToAccount`

🔵 **[G-SFR-271]** Core - AccountToCredentialId
THE SYSTEM SHALL `accountToCredentialId`함수  (입력: account: : string)를 통해 accountToCredentialId 작업을 수행해야 한다 -> : CredentialId | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/types.ts` - `accountToCredentialId`

🔵 **[G-SFR-272]** Core - DocsExist
THE SYSTEM SHALL `docsExist`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/index.ts` - `docsExist`

🔵 **[G-SFR-273]** Core - ListDocs
THE SYSTEM SHALL `listDocs`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/index.ts` - `listDocs`

🔵 **[G-SFR-274]** Core - InitializeDocs
THE SYSTEM SHALL `initializeDocs`함수 를 통해 초기화를 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/index.ts` - `initializeDocs`

🔵 **[G-SFR-275]** Core - ExtractDomainFromUrl
THE SYSTEM SHALL `extractDomainFromUrl`함수  (입력: url: : string)를 통해 extractDomainFromUrl 작업을 수행해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/source-guides.ts` - `extractDomainFromUrl`

🔵 **[G-SFR-276]** Core - ExtractDomainFromSource
THE SYSTEM SHALL `extractDomainFromSource`함수  (입력: source: : {
  type?: string;
  provider?: string;
  mcp?: { url?: string };
  api?: { baseUrl?: string };
})를 통해 extractDomainFromSource 작업을 수행해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/source-guides.ts` - `extractDomainFromSource`

🔵 **[G-SFR-277]** Core - WriteStreamingOutput
THE SYSTEM SHALL `writeStreamingOutput`함수  (입력: events: : AsyncGenerator<HeadlessEvent>, format: : 'text' | 'json' | 'stream-json')를 통해 데이터를 쓰기해야 한다 -> : Promise<HeadlessResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/output.ts` - `writeStreamingOutput`

🔵 **[G-SFR-278]** Core - CollectAutoLabelRules
THE SYSTEM SHALL `collectAutoLabelRules`함수  (입력: labels: : LabelConfig[])를 통해 collectAutoLabelRules 작업을 수행해야 한다 -> : Array<{
  label: LabelConfig
  rule: AutoLabelRule
}>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/auto/evaluator.ts` - `collectAutoLabelRules`

🔵 **[G-SFR-279]** Core - EvaluateAutoLabels
THE SYSTEM SHALL `evaluateAutoLabels`함수  (입력: message: : string, labels: : LabelConfig[])를 통해 evaluateAutoLabels 작업을 수행해야 한다 -> : AutoLabelMatch[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/auto/evaluator.ts` - `evaluateAutoLabels`

🔵 **[G-SFR-280]** Core - NormalizeValue
THE SYSTEM SHALL `normalizeValue`함수  (입력: raw: : string, valueType: : 'string' | 'number' | 'date')를 통해 normalizeValue 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/auto/normalize.ts` - `normalizeValue`

🔵 **[G-SFR-281]** Core - CreateLabel
THE SYSTEM SHALL `createLabel`함수  (입력: workspaceRootPath: : string, input: : CreateLabelInput)를 통해 새 리소스를 생성해야 한다 -> : LabelConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/crud.ts` - `createLabel`

🔵 **[G-SFR-282]** Core - UpdateLabel
THE SYSTEM SHALL `updateLabel`함수  (입력: workspaceRootPath: : string, labelId: : string, updates: : UpdateLabelInput)를 통해 항목을 갱신해야 한다 -> : LabelConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/crud.ts` - `updateLabel`

🔵 **[G-SFR-283]** Core - DeleteLabel
THE SYSTEM SHALL `deleteLabel`함수  (입력: workspaceRootPath: : string, labelId: : string)를 통해 항목을 삭제해야 한다 -> : { stripped: number }
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/crud.ts` - `deleteLabel`

🔵 **[G-SFR-284]** Core - ReorderLabels
THE SYSTEM SHALL `reorderLabels`함수  (입력: workspaceRootPath: : string, parentId: : string | null, orderedIds: : string[])를 통해 reorderLabels 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/crud.ts` - `reorderLabels`

🔵 **[G-SFR-285]** Core - MoveLabel
THE SYSTEM SHALL `moveLabel`함수  (입력: workspaceRootPath: : string, labelId: : string, newParentId: : string | null)를 통해 moveLabel 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/crud.ts` - `moveLabel`

🔵 **[G-SFR-286]** Core - ListLabels
THE SYSTEM SHALL `listLabels`함수  (입력: workspaceRootPath: : string)를 통해 listLabels 작업을 수행해야 한다 -> : LabelConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `listLabels`

🔵 **[G-SFR-287]** Core - ListLabelsFlat
THE SYSTEM SHALL `listLabelsFlat`함수  (입력: workspaceRootPath: : string)를 통해 listLabelsFlat 작업을 수행해야 한다 -> : LabelConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `listLabelsFlat`

🔵 **[G-SFR-288]** Core - GetLabel
THE SYSTEM SHALL `getLabel`함수  (입력: workspaceRootPath: : string, labelId: : string)를 통해 값을 조회해야 한다 -> : LabelConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `getLabel`

🔵 **[G-SFR-289]** Core - IsValidLabelId
THE SYSTEM SHALL `isValidLabelId`함수  (입력: workspaceRootPath: : string, labelId: : string)를 통해 isValidLabelId 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `isValidLabelId`

🔵 **[G-SFR-290]** Core - IsValidLabelIdFormat
THE SYSTEM SHALL `isValidLabelIdFormat`함수  (입력: labelId: : string)를 통해 isValidLabelIdFormat 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `isValidLabelIdFormat`

🔵 **[G-SFR-291]** Core - FlattenLabels
THE SYSTEM SHALL `flattenLabels`함수  (입력: labels: : LabelConfig[])를 통해 flattenLabels 작업을 수행해야 한다 -> : LabelConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `flattenLabels`

🔵 **[G-SFR-292]** Core - FindLabelById
THE SYSTEM SHALL `findLabelById`함수  (입력: labels: : LabelConfig[], id: : string)를 통해 항목을 검색해야 한다 -> : LabelConfig | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `findLabelById`

🔵 **[G-SFR-293]** Core - GetDescendantIds
THE SYSTEM SHALL `getDescendantIds`함수  (입력: labels: : LabelConfig[], parentId: : string)를 통해 값을 조회해야 한다 -> : string[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `getDescendantIds`

🔵 **[G-SFR-294]** Core - FindParent
THE SYSTEM SHALL `findParent`함수  (입력: labels: : LabelConfig[], targetId: : string)를 통해 항목을 검색해야 한다 -> : LabelConfig | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `findParent`

🔵 **[G-SFR-295]** Core - CollectAllIds
THE SYSTEM SHALL `collectAllIds`함수  (입력: labels: : LabelConfig[])를 통해 collectAllIds 작업을 수행해야 한다 -> : Set<string>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `collectAllIds`

🔵 **[G-SFR-296]** Core - BuildLabelTree
THE SYSTEM SHALL `buildLabelTree`함수  (입력: labels: : LabelConfig[])를 통해 객체를 구축해야 한다 -> : LabelTreeNode[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `buildLabelTree`

🔵 **[G-SFR-297]** Core - GetLabelDisplayName
THE SYSTEM SHALL `getLabelDisplayName`함수  (입력: labels: : LabelConfig[], labelId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `getLabelDisplayName`

🔵 **[G-SFR-298]** Core - ExtractLabelId
THE SYSTEM SHALL `extractLabelId`함수  (입력: entry: : string)를 통해 extractLabelId 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/values.ts` - `extractLabelId`

🔵 **[G-SFR-299]** Core - GetValidationErrorMessage
THE SYSTEM SHALL `getValidationErrorMessage`함수  (입력: result: : McpValidationResult, context: : { transport?: string })를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/validation.ts` - `getValidationErrorMessage`

🔵 **[G-SFR-300]** Core - FindProjectContextFile
THE SYSTEM SHALL `findProjectContextFile`함수  (입력: directory: : string)를 통해 항목을 검색해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `findProjectContextFile`

🔵 **[G-SFR-301]** Core - FindAllProjectContextFiles
THE SYSTEM SHALL `findAllProjectContextFiles`함수  (입력: directory: : string)를 통해 항목을 검색해야 한다 -> : string[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `findAllProjectContextFiles`

🔵 **[G-SFR-302]** Core - ReadProjectContextFile
THE SYSTEM SHALL `readProjectContextFile`함수  (입력: directory: : string)를 통해 데이터를 읽기해야 한다 -> : { filename: string; content: string } | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `readProjectContextFile`

🔵 **[G-SFR-303]** Core - GetWorkingDirectoryContext
THE SYSTEM SHALL `getWorkingDirectoryContext`함수  (입력: workingDirectory: : string, isSessionRoot: : boolean, bashCwd: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `getWorkingDirectoryContext`

🔵 **[G-SFR-304]** Core - GetSystemPrompt
THE SYSTEM SHALL `getSystemPrompt`함수  (입력: pinnedPreferencesPrompt: : string, debugMode: : DebugModeConfig, workspaceRootPath: : string, workingDirectory: : string, preset: : SystemPromptPreset | string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `getSystemPrompt`

🔵 **[G-SFR-305]** Core - FuzzyFilter
THE SYSTEM SHALL `fuzzyFilter`함수  (입력: items: : T[], query: : string, getText: : (item: T) => string)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : FuzzyResult<T>[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/search/fuzzy.ts` - `fuzzyFilter`

🔵 **[G-SFR-306]** Core - FuzzyScore
THE SYSTEM SHALL `fuzzyScore`함수  (입력: text: : string, query: : string)를 통해 fuzzyScore 작업을 수행해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/search/fuzzy.ts` - `fuzzyScore`

🔵 **[G-SFR-307]** Core - FuzzyMatch
THE SYSTEM SHALL `fuzzyMatch`함수  (입력: text: : string, query: : string)를 통해 fuzzyMatch 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/search/fuzzy.ts` - `fuzzyMatch`

🔵 **[G-SFR-308]** Core - ReadSessionHeader
THE SYSTEM SHALL `readSessionHeader`함수  (입력: sessionFile: : string)를 통해 데이터를 읽기해야 한다 -> : SessionHeader | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `readSessionHeader`

🔵 **[G-SFR-309]** Core - ReadSessionJsonl
THE SYSTEM SHALL `readSessionJsonl`함수  (입력: sessionFile: : string)를 통해 데이터를 읽기해야 한다 -> : StoredSession | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `readSessionJsonl`

🔵 **[G-SFR-310]** Core - WriteSessionJsonl
THE SYSTEM SHALL `writeSessionJsonl`함수  (입력: sessionFile: : string, session: : StoredSession)를 통해 데이터를 쓰기해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `writeSessionJsonl`

🔵 **[G-SFR-311]** Core - CreateSessionHeader
THE SYSTEM SHALL `createSessionHeader`함수  (입력: session: : StoredSession)를 통해 새 리소스를 생성해야 한다 -> : SessionHeader
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `createSessionHeader`

🔵 **[G-SFR-312]** Core - ReadSessionMessages
THE SYSTEM SHALL `readSessionMessages`함수  (입력: sessionFile: : string)를 통해 데이터를 읽기해야 한다 -> : StoredMessage[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `readSessionMessages`

🔵 **[G-SFR-313]** Core - GenerateDatePrefix
THE SYSTEM SHALL `generateDatePrefix`함수  (입력: date: : Date)를 통해 generateDatePrefix 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/slug-generator.ts` - `generateDatePrefix`

🔵 **[G-SFR-314]** Core - GenerateHumanSlug
THE SYSTEM SHALL `generateHumanSlug`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/slug-generator.ts` - `generateHumanSlug`

🔵 **[G-SFR-315]** Core - GenerateUniqueSessionId
THE SYSTEM SHALL `generateUniqueSessionId`함수  (입력: existingIds: : Set<string> | string[], date: : Date)를 통해 generateUniqueSessionId 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/slug-generator.ts` - `generateUniqueSessionId`

🔵 **[G-SFR-316]** Core - IsHumanReadableId
THE SYSTEM SHALL `isHumanReadableId`함수  (입력: sessionId: : string)를 통해 isHumanReadableId 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/slug-generator.ts` - `isHumanReadableId`

🔵 **[G-SFR-317]** Core - EnsureSessionsDir
THE SYSTEM SHALL `ensureSessionsDir`함수  (입력: workspaceRootPath: : string)를 통해 ensureSessionsDir 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `ensureSessionsDir`

🔵 **[G-SFR-318]** Core - GetSessionPath
THE SYSTEM SHALL `getSessionPath`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getSessionPath`

🔵 **[G-SFR-319]** Core - GetSessionFilePath
THE SYSTEM SHALL `getSessionFilePath`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getSessionFilePath`

🔵 **[G-SFR-320]** Core - EnsureSessionDir
THE SYSTEM SHALL `ensureSessionDir`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 ensureSessionDir 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `ensureSessionDir`

🔵 **[G-SFR-321]** Core - GetSessionAttachmentsPath
THE SYSTEM SHALL `getSessionAttachmentsPath`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getSessionAttachmentsPath`

🔵 **[G-SFR-322]** Core - GetSessionPlansPath
THE SYSTEM SHALL `getSessionPlansPath`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getSessionPlansPath`

🔵 **[G-SFR-323]** Core - GenerateSessionId
THE SYSTEM SHALL `generateSessionId`함수  (입력: workspaceRootPath: : string)를 통해 generateSessionId 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `generateSessionId`

🔵 **[G-SFR-324]** Core - CreateSession
THE SYSTEM SHALL `createSession`함수  (입력: workspaceRootPath: : string, options: : {
    name?: string;
    workingDirectory?: string;
    permissionMode?: SessionConfig['permissionMode'];
    enabledSourceSlugs?: string[];
    model?: string;
    hidden?: boolean;
  })를 통해 새 리소스를 생성해야 한다 -> : Promise<SessionConfig>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `createSession`

🔵 **[G-SFR-325]** Core - GetOrCreateSessionById
THE SYSTEM SHALL `getOrCreateSessionById`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : Promise<SessionConfig>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getOrCreateSessionById`

🔵 **[G-SFR-326]** Core - ListSessions
THE SYSTEM SHALL `listSessions`함수  (입력: workspaceRootPath: : string)를 통해 listSessions 작업을 수행해야 한다 -> : SessionMetadata[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `listSessions`

🔵 **[G-SFR-327]** Core - DeleteSession
THE SYSTEM SHALL `deleteSession`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 항목을 삭제해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `deleteSession`

🔵 **[G-SFR-328]** Core - ClearSessionMessages
THE SYSTEM SHALL `clearSessionMessages`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 clearSessionMessages 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `clearSessionMessages`

🔵 **[G-SFR-329]** Core - UpdateSessionSdkId
THE SYSTEM SHALL `updateSessionSdkId`함수  (입력: workspaceRootPath: : string, sessionId: : string, sdkSessionId: : string)를 통해 항목을 갱신해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `updateSessionSdkId`

🔵 **[G-SFR-330]** Core - UpdateSessionMetadata
THE SYSTEM SHALL `updateSessionMetadata`함수  (입력: workspaceRootPath: : string, sessionId: : string, updates: : Partial<Pick<SessionConfig,
    | 'isFlagged'
    | 'name'
    | 'todoState'
    | 'labels'
    | 'lastReadMessageId'
    | 'hasUnread'
    | 'enabledSourceSlugs'
    | 'workingDirectory'
    | 'permissionMode'
    | 'sharedUrl'
    | 'sharedId'
    | 'model'
  >>)를 통해 항목을 갱신해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `updateSessionMetadata`

🔵 **[G-SFR-331]** Core - FlagSession
THE SYSTEM SHALL `flagSession`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 flagSession 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `flagSession`

🔵 **[G-SFR-332]** Core - UnflagSession
THE SYSTEM SHALL `unflagSession`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 unflagSession 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `unflagSession`

🔵 **[G-SFR-333]** Core - SetSessionTodoState
THE SYSTEM SHALL `setSessionTodoState`함수  (입력: workspaceRootPath: : string, sessionId: : string, todoState: : TodoState)를 통해 값을 설정해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `setSessionTodoState`

🔵 **[G-SFR-334]** Core - SetSessionLabels
THE SYSTEM SHALL `setSessionLabels`함수  (입력: workspaceRootPath: : string, sessionId: : string, labels: : string[])를 통해 값을 설정해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `setSessionLabels`

🔵 **[G-SFR-335]** Core - SetPendingPlanExecution
THE SYSTEM SHALL `setPendingPlanExecution`함수  (입력: workspaceRootPath: : string, sessionId: : string, planPath: : string)를 통해 값을 설정해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `setPendingPlanExecution`

🔵 **[G-SFR-336]** Core - MarkCompactionComplete
THE SYSTEM SHALL `markCompactionComplete`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 markCompactionComplete 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `markCompactionComplete`

🔵 **[G-SFR-337]** Core - ClearPendingPlanExecution
THE SYSTEM SHALL `clearPendingPlanExecution`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 clearPendingPlanExecution 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `clearPendingPlanExecution`

🔵 **[G-SFR-338]** Core - GetPendingPlanExecution
THE SYSTEM SHALL `getPendingPlanExecution`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : { planPath: string; awaitingCompaction: boolean } | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getPendingPlanExecution`

🔵 **[G-SFR-339]** Core - ListFlaggedSessions
THE SYSTEM SHALL `listFlaggedSessions`함수  (입력: workspaceRootPath: : string)를 통해 listFlaggedSessions 작업을 수행해야 한다 -> : SessionMetadata[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `listFlaggedSessions`

🔵 **[G-SFR-340]** Core - ListCompletedSessions
THE SYSTEM SHALL `listCompletedSessions`함수  (입력: workspaceRootPath: : string)를 통해 listCompletedSessions 작업을 수행해야 한다 -> : SessionMetadata[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `listCompletedSessions`

🔵 **[G-SFR-341]** Core - ListInboxSessions
THE SYSTEM SHALL `listInboxSessions`함수  (입력: workspaceRootPath: : string)를 통해 listInboxSessions 작업을 수행해야 한다 -> : SessionMetadata[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `listInboxSessions`

🔵 **[G-SFR-342]** Core - ListPlanFiles
THE SYSTEM SHALL `listPlanFiles`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 listPlanFiles 작업을 수행해야 한다 -> : Array<{ name: string; path: string; modifiedAt: number }>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `listPlanFiles`

🔵 **[G-SFR-343]** Core - DeletePlanFile
THE SYSTEM SHALL `deletePlanFile`함수  (입력: workspaceRootPath: : string, sessionId: : string, fileName: : string)를 통해 항목을 삭제해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `deletePlanFile`

🔵 **[G-SFR-344]** Core - GetMostRecentPlanFile
THE SYSTEM SHALL `getMostRecentPlanFile`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : { name: string; path: string } | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getMostRecentPlanFile`

🔵 **[G-SFR-345]** Core - EnsureAttachmentsDir
THE SYSTEM SHALL `ensureAttachmentsDir`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 ensureAttachmentsDir 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `ensureAttachmentsDir`

🔵 **[G-SFR-346]** Core - GetSkillIconPath
THE SYSTEM SHALL `getSkillIconPath`함수  (입력: workspaceRoot: : string, slug: : string)를 통해 값을 조회해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `getSkillIconPath`

🔵 **[G-SFR-347]** Core - DeleteSkill
THE SYSTEM SHALL `deleteSkill`함수  (입력: workspaceRoot: : string, slug: : string)를 통해 항목을 삭제해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `deleteSkill`

🔵 **[G-SFR-348]** Core - SkillExists
THE SYSTEM SHALL `skillExists`함수  (입력: workspaceRoot: : string, slug: : string)를 통해 skillExists 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `skillExists`

🔵 **[G-SFR-349]** Core - ListSkillSlugs
THE SYSTEM SHALL `listSkillSlugs`함수  (입력: workspaceRoot: : string)를 통해 listSkillSlugs 작업을 수행해야 한다 -> : string[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `listSkillSlugs`

🔵 **[G-SFR-350]** Core - GetBuiltinSources
THE SYSTEM SHALL `getBuiltinSources`함수  (입력: _workspaceId: : string, _workspaceRootPath: : string)를 통해 값을 조회해야 한다 -> : LoadedSource[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/builtin-sources.ts` - `getBuiltinSources`

🔵 **[G-SFR-351]** Core - GetDocsSource
THE SYSTEM SHALL `getDocsSource`함수  (입력: workspaceId: : string, workspaceRootPath: : string)를 통해 값을 조회해야 한다 -> : LoadedSource
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/builtin-sources.ts` - `getDocsSource`

🔵 **[G-SFR-352]** Core - IsBuiltinSource
THE SYSTEM SHALL `isBuiltinSource`함수  (입력: _slug: : string)를 통해 isBuiltinSource 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/builtin-sources.ts` - `isBuiltinSource`

🔵 **[G-SFR-353]** Core - NormalizeMcpUrl
THE SYSTEM SHALL `normalizeMcpUrl`함수  (입력: url: : string)를 통해 normalizeMcpUrl 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/server-builder.ts` - `normalizeMcpUrl`

🔵 **[G-SFR-354]** Core - GetSourcePath
THE SYSTEM SHALL `getSourcePath`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `getSourcePath`

🔵 **[G-SFR-355]** Core - EnsureSourcesDir
THE SYSTEM SHALL `ensureSourcesDir`함수  (입력: workspaceRootPath: : string)를 통해 ensureSourcesDir 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `ensureSourcesDir`

🔵 **[G-SFR-356]** Core - ExtractTagline
THE SYSTEM SHALL `extractTagline`함수  (입력: guide: : SourceGuide | null)를 통해 extractTagline 작업을 수행해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `extractTagline`

🔵 **[G-SFR-357]** Core - FindSourceIcon
THE SYSTEM SHALL `findSourceIcon`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 항목을 검색해야 한다 -> : string | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `findSourceIcon`

🔵 **[G-SFR-358]** Core - GetSourcesBySlugs
THE SYSTEM SHALL `getSourcesBySlugs`함수  (입력: workspaceRootPath: : string, slugs: : string[])를 통해 값을 조회해야 한다 -> : LoadedSource[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `getSourcesBySlugs`

🔵 **[G-SFR-359]** Core - GenerateSourceSlug
THE SYSTEM SHALL `generateSourceSlug`함수  (입력: workspaceRootPath: : string, name: : string)를 통해 generateSourceSlug 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `generateSourceSlug`

🔵 **[G-SFR-360]** Core - CreateSource
THE SYSTEM SHALL `createSource`함수  (입력: workspaceRootPath: : string, input: : CreateSourceInput)를 통해 새 리소스를 생성해야 한다 -> : Promise<FolderSourceConfig>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `createSource`

🔵 **[G-SFR-361]** Core - DeleteSource
THE SYSTEM SHALL `deleteSource`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 항목을 삭제해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `deleteSource`

🔵 **[G-SFR-362]** Core - SourceExists
THE SYSTEM SHALL `sourceExists`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 sourceExists 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `sourceExists`

🔵 **[G-SFR-363]** Core - InferGoogleServiceFromUrl
THE SYSTEM SHALL `inferGoogleServiceFromUrl`함수  (입력: baseUrl: : string | undefined)를 통해 inferGoogleServiceFromUrl 작업을 수행해야 한다 -> : GoogleService | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `inferGoogleServiceFromUrl`

🔵 **[G-SFR-364]** Core - InferSlackServiceFromUrl
THE SYSTEM SHALL `inferSlackServiceFromUrl`함수  (입력: baseUrl: : string | undefined)를 통해 inferSlackServiceFromUrl 작업을 수행해야 한다 -> : SlackService | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `inferSlackServiceFromUrl`

🔵 **[G-SFR-365]** Core - InferMicrosoftServiceFromUrl
THE SYSTEM SHALL `inferMicrosoftServiceFromUrl`함수  (입력: baseUrl: : string | undefined)를 통해 inferMicrosoftServiceFromUrl 작업을 수행해야 한다 -> : MicrosoftService | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `inferMicrosoftServiceFromUrl`

🔵 **[G-SFR-366]** Core - CreateStatus
THE SYSTEM SHALL `createStatus`함수  (입력: workspaceRootPath: : string, input: : CreateStatusInput)를 통해 새 리소스를 생성해야 한다 -> : StatusConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/crud.ts` - `createStatus`

🔵 **[G-SFR-367]** Core - UpdateStatus
THE SYSTEM SHALL `updateStatus`함수  (입력: workspaceRootPath: : string, statusId: : string, updates: : UpdateStatusInput)를 통해 항목을 갱신해야 한다 -> : StatusConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/crud.ts` - `updateStatus`

🔵 **[G-SFR-368]** Core - DeleteStatus
THE SYSTEM SHALL `deleteStatus`함수  (입력: workspaceRootPath: : string, statusId: : string)를 통해 항목을 삭제해야 한다 -> : { migrated: number }
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/crud.ts` - `deleteStatus`

🔵 **[G-SFR-369]** Core - ReorderStatuses
THE SYSTEM SHALL `reorderStatuses`함수  (입력: workspaceRootPath: : string, orderedIds: : string[])를 통해 reorderStatuses 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/crud.ts` - `reorderStatuses`

🔵 **[G-SFR-370]** Core - ResetToDefaults
THE SYSTEM SHALL `resetToDefaults`함수  (입력: workspaceRootPath: : string)를 통해 resetToDefaults 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/crud.ts` - `resetToDefaults`

🔵 **[G-SFR-371]** Core - EnsureDefaultIconFiles
THE SYSTEM SHALL `ensureDefaultIconFiles`함수  (입력: workspaceRootPath: : string)를 통해 ensureDefaultIconFiles 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `ensureDefaultIconFiles`

🔵 **[G-SFR-372]** Core - GetStatus
THE SYSTEM SHALL `getStatus`함수  (입력: workspaceRootPath: : string, statusId: : string)를 통해 값을 조회해야 한다 -> : StatusConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `getStatus`

🔵 **[G-SFR-373]** Core - ListStatuses
THE SYSTEM SHALL `listStatuses`함수  (입력: workspaceRootPath: : string)를 통해 listStatuses 작업을 수행해야 한다 -> : StatusConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `listStatuses`

🔵 **[G-SFR-374]** Core - IsValidStatusId
THE SYSTEM SHALL `isValidStatusId`함수  (입력: workspaceRootPath: : string, statusId: : string)를 통해 isValidStatusId 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `isValidStatusId`

🔵 **[G-SFR-375]** Core - GetStatusCategory
THE SYSTEM SHALL `getStatusCategory`함수  (입력: workspaceRootPath: : string, statusId: : string)를 통해 값을 조회해야 한다 -> : StatusCategory | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `getStatusCategory`

🔵 **[G-SFR-376]** Core - FindStatusIcon
THE SYSTEM SHALL `findStatusIcon`함수  (입력: workspaceRootPath: : string, statusId: : string)를 통해 항목을 검색해야 한다 -> : string | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `findStatusIcon`

🔵 **[G-SFR-377]** Core - EnsureDirectory
THE SYSTEM SHALL `ensureDirectory`함수  (입력: path: : string)를 통해 ensureDirectory 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/install.ts` - `ensureDirectory`

🔵 **[G-SFR-378]** Core - InstallArchive
THE SYSTEM SHALL `installArchive`함수  (입력: params: : { archiveData: ArrayBuffer, version: string })를 통해 installArchive 작업을 수행해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/install.ts` - `installArchive`

🔵 **[G-SFR-379]** Core - Install
THE SYSTEM SHALL `install`함수  (입력: version: : string | null)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : Promise<VersionInstallResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/install.ts` - `install`

🔵 **[G-SFR-380]** Core - CheckAndUpdate
THE SYSTEM SHALL `checkAndUpdate`함수 를 통해 입력을 검증해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/install.ts` - `checkAndUpdate`

🔵 **[G-SFR-381]** Core - CompileView
THE SYSTEM SHALL `compileView`함수  (입력: config: : ViewConfig)를 통해 compileView 작업을 수행해야 한다 -> : CompiledView | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/evaluator.ts` - `compileView`

🔵 **[G-SFR-382]** Core - CompileAllViews
THE SYSTEM SHALL `compileAllViews`함수  (입력: configs: : ViewConfig[])를 통해 compileAllViews 작업을 수행해야 한다 -> : CompiledView[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/evaluator.ts` - `compileAllViews`

🔵 **[G-SFR-383]** Core - EvaluateViews
THE SYSTEM SHALL `evaluateViews`함수  (입력: context: : ViewEvaluationContext, compiled: : CompiledView[])를 통해 evaluateViews 작업을 수행해야 한다 -> : ViewConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/evaluator.ts` - `evaluateViews`

🔵 **[G-SFR-384]** Core - BuildViewContext
THE SYSTEM SHALL `buildViewContext`함수  (입력: meta: : {
  name?: string;
  preview?: string;
  todoState?: string;
  permissionMode?: string;
  model?: string;
  lastMessageRole?: string;
  lastMessageAt?: number;
  createdAt?: number;
  messageCount?: number;
  isFlagged?: boolean;
  hasUnread?: boolean;
  isProcessing?: boolean;
  labels?: string[];
  tokenUsage?: {
    inputTokens?: number;
    outputTokens?: number;
    totalTokens?: number;
    costUsd?: number;
    contextTokens?: number;
  };
})를 통해 객체를 구축해야 한다 -> : ViewEvaluationContext
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/evaluator.ts` - `buildViewContext`

🔵 **[G-SFR-385]** Core - ListViews
THE SYSTEM SHALL `listViews`함수  (입력: workspaceRootPath: : string)를 통해 listViews 작업을 수행해야 한다 -> : ViewConfig[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/storage.ts` - `listViews`

🔵 **[G-SFR-386]** Core - EnsureDefaultWorkspacesDir
THE SYSTEM SHALL `ensureDefaultWorkspacesDir`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `ensureDefaultWorkspacesDir`

🔵 **[G-SFR-387]** Core - GenerateSlug
THE SYSTEM SHALL `generateSlug`함수  (입력: name: : string)를 통해 generateSlug 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `generateSlug`

🔵 **[G-SFR-388]** Core - GenerateUniqueWorkspacePath
THE SYSTEM SHALL `generateUniqueWorkspacePath`함수  (입력: name: : string, baseDir: : string)를 통해 generateUniqueWorkspacePath 작업을 수행해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `generateUniqueWorkspacePath`

🔵 **[G-SFR-389]** Core - CreateWorkspaceAtPath
THE SYSTEM SHALL `createWorkspaceAtPath`함수  (입력: rootPath: : string, name: : string, defaults: : WorkspaceConfig['defaults'])를 통해 새 리소스를 생성해야 한다 -> : WorkspaceConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `createWorkspaceAtPath`

🔵 **[G-SFR-390]** Core - DeleteWorkspaceFolder
THE SYSTEM SHALL `deleteWorkspaceFolder`함수  (입력: rootPath: : string)를 통해 항목을 삭제해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `deleteWorkspaceFolder`

🔵 **[G-SFR-391]** Core - IsValidWorkspace
THE SYSTEM SHALL `isValidWorkspace`함수  (입력: rootPath: : string)를 통해 isValidWorkspace 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `isValidWorkspace`

🔵 **[G-SFR-392]** Core - RenameWorkspaceFolder
THE SYSTEM SHALL `renameWorkspaceFolder`함수  (입력: rootPath: : string, newName: : string)를 통해 renameWorkspaceFolder 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `renameWorkspaceFolder`

🔵 **[G-SFR-393]** Core - DiscoverWorkspacesInDefaultLocation
THE SYSTEM SHALL `discoverWorkspacesInDefaultLocation`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `discoverWorkspacesInDefaultLocation`

🔵 **[G-SFR-394]** Core - IsLocalMcpEnabled
THE SYSTEM SHALL `isLocalMcpEnabled`함수  (입력: rootPath: : string)를 통해 isLocalMcpEnabled 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `isLocalMcpEnabled`

🔵 **[G-SFR-395]** Core - EnsurePluginManifest
THE SYSTEM SHALL `ensurePluginManifest`함수  (입력: rootPath: : string, workspaceName: : string)를 통해 ensurePluginManifest 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `ensurePluginManifest`

🔵 **[G-SFR-414]** Core - UsePlatform
THE SYSTEM SHALL `usePlatform`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : PlatformActions
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/context/PlatformContext.tsx` - `usePlatform`

🔵 **[G-SFR-415]** Core - UseShikiTheme
THE SYSTEM SHALL `useShikiTheme`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : string | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/context/ShikiThemeContext.tsx` - `useShikiTheme`

🔵 **[G-SFR-416]** Core - ClassifyFile
THE SYSTEM SHALL `classifyFile`함수  (입력: filePath: : string)를 통해 classifyFile 작업을 수행해야 한다 -> : FileClassification
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/file-classification.ts` - `classifyFile`

🔵 **[G-SFR-417]** Core - UseOverlayMode
THE SYSTEM SHALL `useOverlayMode`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : OverlayMode
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/layout.ts` - `useOverlayMode`

🔵 **[G-SFR-418]** Core - ExtractOverlayData
THE SYSTEM SHALL `extractOverlayData`함수  (입력: activity: : ActivityItem)를 통해 extractOverlayData 작업을 수행해야 한다 -> : OverlayData | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `extractOverlayData`

## 4. 비기능 요구사항 (Non-Functional Requirements)

### 4.1 성능 (Performance)

🔵 **[G-PRR-001]** Core - HandleAsyncOperation
THE SYSTEM SHALL `handleAsyncOperation`함수  (입력: state: : SessionState, event: : AsyncOperationEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleAsyncOperation`

🔵 **[G-PRR-002]** Core - ClearIconCaches
THE SYSTEM SHALL `clearIconCaches`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `clearIconCaches`

🔵 **[G-PRR-003]** Core - ClearSourceIconCaches
THE SYSTEM SHALL `clearSourceIconCaches`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `clearSourceIconCaches`

🔵 **[G-PRR-004]** Core - ClearSkillIconCaches
THE SYSTEM SHALL `clearSkillIconCaches`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `clearSkillIconCaches`

🔵 **[G-PRR-005]** Core - ReadSessionHeaderAsync
THE SYSTEM SHALL `readSessionHeaderAsync`함수  (입력: sessionFile: : string)를 통해 데이터를 읽기해야 한다 -> : Promise<SessionHeader | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/jsonl.ts` - `readSessionHeaderAsync`

### 4.2 보안 (Security)

🔵 **[G-SER-001]** Core - UsePendingPermission
THE SYSTEM SHALL `usePendingPermission`함수  (입력: sessionId: : string)를 통해 usePendingPermission 작업을 수행해야 한다 -> : PermissionRequest | undefined
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `usePendingPermission`

🔵 **[G-SER-002]** Core - HandlePermissionModeChanged
THE SYSTEM SHALL `handlePermissionModeChanged`함수  (입력: state: : SessionState, event: : PermissionModeChangedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handlePermissionModeChanged`

🔵 **[G-SER-003]** Core - HandlePermissionRequest
THE SYSTEM SHALL `handlePermissionRequest`함수  (입력: state: : SessionState, event: : PermissionRequestEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handlePermissionRequest`

🔵 **[G-SER-004]** Core - HandleAuthRequest
THE SYSTEM SHALL `handleAuthRequest`함수  (입력: state: : SessionState, event: : AuthRequestEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleAuthRequest`

🔵 **[G-SER-005]** Core - HandleAuthCompleted
THE SYSTEM SHALL `handleAuthCompleted`함수  (입력: state: : SessionState, event: : AuthCompletedEvent)를 통해 이벤트를 처리해야 한다 -> : ProcessResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/handlers/session.ts` - `handleAuthCompleted`

🔵 **[G-SER-006]** Core - MockPermissionRequest
THE SYSTEM SHALL `mockPermissionRequest`함수  (입력: overrides: : Partial<PermissionRequest>)를 통해 mockPermissionRequest 작업을 수행해야 한다 -> : PermissionRequest
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/adapters/input-adapters.tsx` - `mockPermissionRequest`

🔵 **[G-SER-007]** Core - RequestToolPermission
THE SYSTEM SHALL `requestToolPermission`함수  (입력: toolName: : string, command: : string, description: : string)를 통해 requestToolPermission 작업을 수행해야 한다 -> : Promise<boolean>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `requestToolPermission`

🔵 **[G-SER-008]** Core - ResolveGlobalPermission
THE SYSTEM SHALL `resolveGlobalPermission`함수  (입력: requestId: : string, allowed: : boolean)를 통해 resolveGlobalPermission 작업을 수행해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `resolveGlobalPermission`

🔵 **[G-SER-009]** Core - ClearGlobalPermissions
THE SYSTEM SHALL `clearGlobalPermissions`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `clearGlobalPermissions`

🔵 **[G-SER-010]** Core - CyclePermissionMode
THE SYSTEM SHALL `cyclePermissionMode`함수  (입력: sessionId: : string, enabledModes: : PermissionMode[])를 통해 cyclePermissionMode 작업을 수행해야 한다 -> : PermissionMode
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `cyclePermissionMode`

🔵 **[G-SER-011]** Core - EnsureDefaultPermissions
THE SYSTEM SHALL `ensureDefaultPermissions`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `ensureDefaultPermissions`

🔵 **[G-SER-012]** Core - LoadDefaultPermissions
THE SYSTEM SHALL `loadDefaultPermissions`함수 를 통해 데이터를 로드해야 한다 -> : PermissionsCustomConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `loadDefaultPermissions`

🔵 **[G-SER-013]** Core - GetSourcePermissionsPath
THE SYSTEM SHALL `getSourcePermissionsPath`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `getSourcePermissionsPath`

🔵 **[G-SER-014]** Core - LoadWorkspacePermissionsConfig
THE SYSTEM SHALL `loadWorkspacePermissionsConfig`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : PermissionsCustomConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `loadWorkspacePermissionsConfig`

🔵 **[G-SER-015]** Core - LoadSourcePermissionsConfig
THE SYSTEM SHALL `loadSourcePermissionsConfig`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 데이터를 로드해야 한다 -> : PermissionsCustomConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `loadSourcePermissionsConfig`

🔵 **[G-SER-016]** Core - CreateOAuthTriggerTool
THE SYSTEM SHALL `createOAuthTriggerTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createOAuthTriggerTool`

🔵 **[G-SER-017]** Core - CreateGoogleOAuthTriggerTool
THE SYSTEM SHALL `createGoogleOAuthTriggerTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createGoogleOAuthTriggerTool`

🔵 **[G-SER-018]** Core - CreateSlackOAuthTriggerTool
THE SYSTEM SHALL `createSlackOAuthTriggerTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createSlackOAuthTriggerTool`

🔵 **[G-SER-019]** Core - CreateMicrosoftOAuthTriggerTool
THE SYSTEM SHALL `createMicrosoftOAuthTriggerTool`함수  (입력: sessionId: : string, workspaceRootPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `createMicrosoftOAuthTriggerTool`

🔵 **[G-SER-020]** Core - GetThinkingTokens
THE SYSTEM SHALL `getThinkingTokens`함수  (입력: level: : ThinkingLevel, modelId: : string)를 통해 값을 조회해야 한다 -> : number
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/thinking-levels.ts` - `getThinkingTokens`

🔵 **[G-SER-021]** Core - StartClaudeOAuth
THE SYSTEM SHALL `startClaudeOAuth`함수  (입력: onStatus: : (message: string) => void)를 통해 시작을 수행해야 한다 -> : Promise<string>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `startClaudeOAuth`

🔵 **[G-SER-022]** Core - ClearOAuthState
THE SYSTEM SHALL `clearOAuthState`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `clearOAuthState`

🔵 **[G-SER-023]** Core - AuthenticateWithClaude
THE SYSTEM SHALL `authenticateWithClaude`함수  (입력: options: : {
  onStatus?: (message: string) => void
  getAuthorizationCode: () => Promise<string>
})를 통해 authenticateWithClaude 작업을 수행해야 한다 -> : Promise<ClaudeTokens>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `authenticateWithClaude`

🔵 **[G-SER-024]** Core - RefreshClaudeToken
THE SYSTEM SHALL `refreshClaudeToken`함수  (입력: refreshToken: : string)를 통해 refreshClaudeToken 작업을 수행해야 한다 -> : Promise<{
  accessToken: string;
  refreshToken?: string;
  expiresAt?: number;
}>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-token.ts` - `refreshClaudeToken`

🔵 **[G-SER-025]** Core - IsTokenExpired
THE SYSTEM SHALL `isTokenExpired`함수  (입력: expiresAt: : number)를 통해 isTokenExpired 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-token.ts` - `isTokenExpired`

🔵 **[G-SER-026]** Core - RefreshGoogleToken
THE SYSTEM SHALL `refreshGoogleToken`함수  (입력: refreshToken: : string)를 통해 refreshGoogleToken 작업을 수행해야 한다 -> : Promise<{
  accessToken: string;
  expiresAt?: number;
}>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/google-oauth.ts` - `refreshGoogleToken`

🔵 **[G-SER-027]** Core - StartGoogleOAuth
THE SYSTEM SHALL `startGoogleOAuth`함수  (입력: options: : GoogleOAuthOptions)를 통해 시작을 수행해야 한다 -> : Promise<GoogleOAuthResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/google-oauth.ts` - `startGoogleOAuth`

🔵 **[G-SER-028]** Core - RefreshMicrosoftToken
THE SYSTEM SHALL `refreshMicrosoftToken`함수  (입력: refreshToken: : string)를 통해 refreshMicrosoftToken 작업을 수행해야 한다 -> : Promise<{
  accessToken: string;
  refreshToken?: string;
  expiresAt?: number;
}>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/microsoft-oauth.ts` - `refreshMicrosoftToken`

🔵 **[G-SER-029]** Core - StartMicrosoftOAuth
THE SYSTEM SHALL `startMicrosoftOAuth`함수  (입력: options: : MicrosoftOAuthOptions)를 통해 시작을 수행해야 한다 -> : Promise<MicrosoftOAuthResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/microsoft-oauth.ts` - `startMicrosoftOAuth`

🔵 **[G-SER-030]** Core - RefreshSlackToken
THE SYSTEM SHALL `refreshSlackToken`함수  (입력: refreshToken: : string, clientId: : string)를 통해 refreshSlackToken 작업을 수행해야 한다 -> : Promise<{ accessToken: string; expiresAt?: number }>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/slack-oauth.ts` - `refreshSlackToken`

🔵 **[G-SER-031]** Core - StartSlackOAuth
THE SYSTEM SHALL `startSlackOAuth`함수  (입력: options: : SlackOAuthOptions)를 통해 시작을 수행해야 한다 -> : Promise<SlackOAuthResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/slack-oauth.ts` - `startSlackOAuth`

🔵 **[G-SER-032]** Core - PerformTokenRefresh
THE SYSTEM SHALL `performTokenRefresh`함수  (입력: manager: : ReturnType<typeof getCredentialManager>, refreshToken: : string, originalSource: : 'native' | 'cli' | undefined)를 통해 결과를 반환하고 오류를 처리해야 한다 -> : Promise<TokenResult>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `performTokenRefresh`

🔵 **[G-SER-033]** Core - ValidateDefaultPermissions
THE SYSTEM SHALL `validateDefaultPermissions`함수 를 통해 유효성을 검증해야 한다 -> : ValidationResult
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `validateDefaultPermissions`

🔵 **[G-SER-034]** Core - BuildAuthorizationHeader
THE SYSTEM SHALL `buildAuthorizationHeader`함수  (입력: authScheme: : string | undefined, token: : string)를 통해 객체를 구축해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/api-tools.ts` - `buildAuthorizationHeader`

🔵 **[G-SER-035]** Core - SourceNeedsAuthentication
THE SYSTEM SHALL `sourceNeedsAuthentication`함수  (입력: source: : LoadedSource)를 통해 sourceNeedsAuthentication 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/credential-manager.ts` - `sourceNeedsAuthentication`

🔵 **[G-SER-036]** Core - MarkSourceAuthenticated
THE SYSTEM SHALL `markSourceAuthenticated`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 markSourceAuthenticated 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `markSourceAuthenticated`

🔵 **[G-SER-037]** Core - IsApiOAuthProvider
THE SYSTEM SHALL `isApiOAuthProvider`함수  (입력: provider: : string | undefined)를 통해 isApiOAuthProvider 작업을 수행해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `isApiOAuthProvider`

## 5. 인터페이스 요구사항 (Interface Requirements)

🔵 **[G-INR-001]** Core - EnsureMockElectronAPI
THE SYSTEM SHALL `ensureMockElectronAPI`함수 를 통해 값을 조회하거나 상태를 반환해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/mock-utils.ts` - `ensureMockElectronAPI`

🔵 **[G-INR-002]** Core - ClipEndpointsToNodes
THE SYSTEM SHALL `clipEndpointsToNodes`함수  (입력: points: : Point[], sourceNode: : NodeRect | null, targetNode: : NodeRect | null)를 통해 clipEndpointsToNodes 작업을 수행해야 한다 -> : Point[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `clipEndpointsToNodes`

🔵 **[G-INR-003]** Core - IsApiEndpointAllowed
THE SYSTEM SHALL `isApiEndpointAllowed`함수  (입력: method: : string, path: : string | undefined, permissionsContext: : PermissionsContext)를 통해 isApiEndpointAllowed 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `isApiEndpointAllowed`

🔵 **[G-INR-004]** Core - IsApiEndpointAllowed
THE SYSTEM SHALL `isApiEndpointAllowed`함수  (입력: method: : string, path: : string, config: : MergedPermissionsConfig)를 통해 isApiEndpointAllowed 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `isApiEndpointAllowed`

🔵 **[G-INR-005]** Core - UpdateApiKey
THE SYSTEM SHALL `updateApiKey`함수  (입력: newApiKey: : string)를 통해 항목을 갱신해야 한다 -> : Promise<boolean>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `updateApiKey`

🔵 **[G-INR-006]** Core - ClearLastApiError
THE SYSTEM SHALL `clearLastApiError`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/network-interceptor.ts` - `clearLastApiError`

🔵 **[G-INR-007]** Core - CreateApiTool
THE SYSTEM SHALL `createApiTool`함수  (입력: config: : ApiConfig, credential: : ApiCredentialSource, sessionPath: : string)를 통해 새 리소스를 생성해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/api-tools.ts` - `createApiTool`

🔵 **[G-INR-008]** Core - CreateApiServer
THE SYSTEM SHALL `createApiServer`함수  (입력: config: : ApiConfig, credential: : ApiCredentialSource, sessionPath: : string)를 통해 새 리소스를 생성해야 한다 -> : ReturnType<typeof createSdkMcpServer>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/api-tools.ts` - `createApiServer`

## 6. 데이터 요구사항 (Data Requirements)

🔵 **[G-DAR-001]** Core - UpdateOnLaunchResult
THE SYSTEM SHALL `UpdateOnLaunchResult` 데이터 구조체를 제공하며, 0 개의 필드로 UpdateOnLaunchResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/auto-update.ts` - `UpdateOnLaunchResult`

🔵 **[G-DAR-002]** Core - DeepLinkTarget
THE SYSTEM SHALL `DeepLinkTarget` 데이터 구조체를 제공하며, 0 개의 필드로 DeepLinkTarget 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts` - `DeepLinkTarget`

🔵 **[G-DAR-003]** Core - DeepLinkResult
THE SYSTEM SHALL `DeepLinkResult` 데이터 구조체를 제공하며, 0 개의 필드로 DeepLinkResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts` - `DeepLinkResult`

🔵 **[G-DAR-004]** Core - DeepLinkNavigation
THE SYSTEM SHALL `DeepLinkNavigation` 데이터 구조체를 제공하며, 0 개의 필드로 DeepLinkNavigation 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/deep-link.ts` - `DeepLinkNavigation`

🔵 **[G-DAR-005]** Core - LoadPreferences
THE SYSTEM SHALL `loadPreferences`함수 를 통해 데이터를 로드해야 한다 -> : UserPreferences | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts` - `loadPreferences`

🔵 **[G-DAR-006]** Core - UserPreferences
THE SYSTEM SHALL `UserPreferences` 데이터 구조체를 제공하며, 0 개의 필드로 UserPreferences 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts` - `UserPreferences`

🔵 **[G-DAR-007]** Core - ConfigWatcherCallbacks
THE SYSTEM SHALL `ConfigWatcherCallbacks` 데이터 구조체를 제공하며, 0 개의 필드로 ConfigWatcherCallbacks 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts` - `ConfigWatcherCallbacks`

🔵 **[G-DAR-008]** Core - ConfigWatcher
THE SYSTEM SHALL `ConfigWatcher` 데이터 구조체를 제공하며, 11 개의 필드로 ConfigWatcher 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/lib/config-watcher.ts` - `ConfigWatcher`

🔵 **[G-DAR-009]** Core - SearchMatch
THE SYSTEM SHALL `SearchMatch` 데이터 구조체를 제공하며, 0 개의 필드로 SearchMatch 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts` - `SearchMatch`

🔵 **[G-DAR-010]** Core - SessionSearchResult
THE SYSTEM SHALL `SessionSearchResult` 데이터 구조체를 제공하며, 0 개의 필드로 SessionSearchResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts` - `SessionSearchResult`

🔵 **[G-DAR-011]** Core - SearchOptions
THE SYSTEM SHALL `SearchOptions` 데이터 구조체를 제공하며, 0 개의 필드로 SearchOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/search.ts` - `SearchOptions`

🔵 **[G-DAR-012]** Core - SessionManager
THE SYSTEM SHALL `SessionManager` 데이터 구조체를 제공하며, 8 개의 필드로 SessionManager 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/sessions.ts` - `SessionManager`

🔵 **[G-DAR-013]** Core - LoadShellEnv
THE SYSTEM SHALL `loadShellEnv`함수 를 통해 데이터를 로드해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/shell-env.ts` - `loadShellEnv`

🔵 **[G-DAR-014]** Core - CreateWindowOptions
THE SYSTEM SHALL `CreateWindowOptions` 데이터 구조체를 제공하며, 0 개의 필드로 CreateWindowOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-manager.ts` - `CreateWindowOptions`

🔵 **[G-DAR-015]** Core - WindowManager
THE SYSTEM SHALL `WindowManager` 데이터 구조체를 제공하며, 2 개의 필드로 WindowManager 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-manager.ts` - `WindowManager`

🔵 **[G-DAR-016]** Core - SaveWindowState
THE SYSTEM SHALL `saveWindowState`함수  (입력: state: : WindowState)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `saveWindowState`

🔵 **[G-DAR-017]** Core - LoadWindowState
THE SYSTEM SHALL `loadWindowState`함수 를 통해 데이터를 로드해야 한다 -> : WindowState | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `loadWindowState`

🔵 **[G-DAR-018]** Core - WindowBounds
THE SYSTEM SHALL `WindowBounds` 데이터 구조체를 제공하며, 0 개의 필드로 WindowBounds 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `WindowBounds`

🔵 **[G-DAR-019]** Core - SavedWindow
THE SYSTEM SHALL `SavedWindow` 데이터 구조체를 제공하며, 0 개의 필드로 SavedWindow 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `SavedWindow`

🔵 **[G-DAR-020]** Core - WindowState
THE SYSTEM SHALL `WindowState` 데이터 구조체를 제공하며, 0 개의 필드로 WindowState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/main/window-state.ts` - `WindowState`

🔵 **[G-DAR-021]** Core - SessionMeta
THE SYSTEM SHALL `SessionMeta` 데이터 구조체를 제공하며, 0 개의 필드로 SessionMeta 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/sessions.ts` - `SessionMeta`

🔵 **[G-DAR-022]** Core - BackgroundTask
THE SYSTEM SHALL `BackgroundTask` 데이터 구조체를 제공하며, 0 개의 필드로 BackgroundTask 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/atoms/sessions.ts` - `BackgroundTask`

🔵 **[G-DAR-023]** Core - ApiKeySubmitData
THE SYSTEM SHALL `ApiKeySubmitData` 데이터 구조체를 제공하며, 0 개의 필드로 ApiKeySubmitData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/apisetup/ApiKeyInput.tsx` - `ApiKeySubmitData`

🔵 **[G-DAR-024]** Core - ApiKeyInputProps
THE SYSTEM SHALL `ApiKeyInputProps` 데이터 구조체를 제공하며, 0 개의 필드로 ApiKeyInputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/apisetup/ApiKeyInput.tsx` - `ApiKeyInputProps`

🔵 **[G-DAR-025]** Core - OAuthConnectProps
THE SYSTEM SHALL `OAuthConnectProps` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthConnectProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/apisetup/OAuthConnect.tsx` - `OAuthConnectProps`

🔵 **[G-DAR-026]** Core - ActiveOptionBadgesProps
THE SYSTEM SHALL `ActiveOptionBadgesProps` 데이터 구조체를 제공하며, 0 개의 필드로 ActiveOptionBadgesProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/ActiveOptionBadges.tsx` - `ActiveOptionBadgesProps`

🔵 **[G-DAR-027]** Core - BackgroundTask
THE SYSTEM SHALL `BackgroundTask` 데이터 구조체를 제공하며, 0 개의 필드로 BackgroundTask 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/ActiveTasksBar.tsx` - `BackgroundTask`

🔵 **[G-DAR-028]** Core - ActiveTasksBarProps
THE SYSTEM SHALL `ActiveTasksBarProps` 데이터 구조체를 제공하며, 0 개의 필드로 ActiveTasksBarProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/ActiveTasksBar.tsx` - `ActiveTasksBarProps`

🔵 **[G-DAR-029]** Core - ChatDisplayHandle
THE SYSTEM SHALL `ChatDisplayHandle` 데이터 구조체를 제공하며, 0 개의 필드로 ChatDisplayHandle 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/ChatDisplay.tsx` - `ChatDisplayHandle`

🔵 **[G-DAR-030]** Core - FreeFormInputProps
THE SYSTEM SHALL `FreeFormInputProps` 데이터 구조체를 제공하며, 0 개의 필드로 FreeFormInputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/input/FreeFormInput.tsx` - `FreeFormInputProps`

🔵 **[G-DAR-031]** Core - FreeFormInputContextBadgeProps
THE SYSTEM SHALL `FreeFormInputContextBadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 FreeFormInputContextBadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/input/FreeFormInputContextBadge.tsx` - `FreeFormInputContextBadgeProps`

🔵 **[G-DAR-032]** Core - StructuredInputState
THE SYSTEM SHALL `StructuredInputState` 데이터 구조체를 제공하며, 0 개의 필드로 StructuredInputState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/input/structured/types.ts` - `StructuredInputState`

🔵 **[G-DAR-033]** Core - PermissionResponse
THE SYSTEM SHALL `PermissionResponse` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionResponse 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/input/structured/types.ts` - `PermissionResponse`

🔵 **[G-DAR-034]** Core - SidebarContextMenuConfig
THE SYSTEM SHALL `SidebarContextMenuConfig` 데이터 구조체를 제공하며, 0 개의 필드로 SidebarContextMenuConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/LeftSidebar.tsx` - `SidebarContextMenuConfig`

🔵 **[G-DAR-035]** Core - SortableConfig
THE SYSTEM SHALL `SortableConfig` 데이터 구조체를 제공하며, 0 개의 필드로 SortableConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/LeftSidebar.tsx` - `SortableConfig`

🔵 **[G-DAR-036]** Core - LinkItem
THE SYSTEM SHALL `LinkItem` 데이터 구조체를 제공하며, 0 개의 필드로 LinkItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/LeftSidebar.tsx` - `LinkItem`

🔵 **[G-DAR-037]** Core - SeparatorItem
THE SYSTEM SHALL `SeparatorItem` 데이터 구조체를 제공하며, 0 개의 필드로 SeparatorItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/LeftSidebar.tsx` - `SeparatorItem`

🔵 **[G-DAR-038]** Core - MainContentPanelProps
THE SYSTEM SHALL `MainContentPanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 MainContentPanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/MainContentPanel.tsx` - `MainContentPanelProps`

🔵 **[G-DAR-039]** Core - NavigatorPanelProps
THE SYSTEM SHALL `NavigatorPanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 NavigatorPanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/NavigatorPanel.tsx` - `NavigatorPanelProps`

🔵 **[G-DAR-040]** Core - PanelProps
THE SYSTEM SHALL `PanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 PanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/Panel.tsx` - `PanelProps`

🔵 **[G-DAR-041]** Core - PanelHeaderProps
THE SYSTEM SHALL `PanelHeaderProps` 데이터 구조체를 제공하며, 0 개의 필드로 PanelHeaderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/PanelHeader.tsx` - `PanelHeaderProps`

🔵 **[G-DAR-042]** Core - RightSidebarProps
THE SYSTEM SHALL `RightSidebarProps` 데이터 구조체를 제공하며, 0 개의 필드로 RightSidebarProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/RightSidebar.tsx` - `RightSidebarProps`

🔵 **[G-DAR-043]** Core - SessionMenuProps
THE SYSTEM SHALL `SessionMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 SessionMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SessionMenu.tsx` - `SessionMenuProps`

🔵 **[G-DAR-044]** Core - SessionSearchHeaderProps
THE SYSTEM SHALL `SessionSearchHeaderProps` 데이터 구조체를 제공하며, 0 개의 필드로 SessionSearchHeaderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SessionSearchHeader.tsx` - `SessionSearchHeaderProps`

🔵 **[G-DAR-045]** Core - SidebarMenuProps
THE SYSTEM SHALL `SidebarMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 SidebarMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SidebarMenu.tsx` - `SidebarMenuProps`

🔵 **[G-DAR-046]** Core - SkillMenuProps
THE SYSTEM SHALL `SkillMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 SkillMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SkillMenu.tsx` - `SkillMenuProps`

🔵 **[G-DAR-047]** Core - SkillsListPanelProps
THE SYSTEM SHALL `SkillsListPanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 SkillsListPanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SkillsListPanel.tsx` - `SkillsListPanelProps`

🔵 **[G-DAR-048]** Core - SourceMenuProps
THE SYSTEM SHALL `SourceMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 SourceMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SourceMenu.tsx` - `SourceMenuProps`

🔵 **[G-DAR-049]** Core - SourcesListPanelProps
THE SYSTEM SHALL `SourcesListPanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 SourcesListPanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/SourcesListPanel.tsx` - `SourcesListPanelProps`

🔵 **[G-DAR-050]** Core - TerminalOverlayData
THE SYSTEM SHALL `TerminalOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 TerminalOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/TaskActionMenu.tsx` - `TerminalOverlayData`

🔵 **[G-DAR-051]** Core - TaskActionMenuProps
THE SYSTEM SHALL `TaskActionMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 TaskActionMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/app-shell/TaskActionMenu.tsx` - `TaskActionMenuProps`

🔵 **[G-DAR-052]** Core - EmptyStateHintProps
THE SYSTEM SHALL `EmptyStateHintProps` 데이터 구조체를 제공하며, 0 개의 필드로 EmptyStateHintProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/chat/EmptyStateHint.tsx` - `EmptyStateHintProps`

🔵 **[G-DAR-053]** Core - Info AlertProps
THE SYSTEM SHALL `Info_AlertProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_AlertProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Alert.tsx` - `Info_AlertProps`

🔵 **[G-DAR-054]** Core - Info BadgeProps
THE SYSTEM SHALL `Info_BadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_BadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Badge.tsx` - `Info_BadgeProps`

🔵 **[G-DAR-055]** Core - Info DataTableProps
THE SYSTEM SHALL `Info_DataTableProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_DataTableProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_DataTable.tsx` - `Info_DataTableProps`

🔵 **[G-DAR-056]** Core - Info GroupedListProps
THE SYSTEM SHALL `Info_GroupedListProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_GroupedListProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_GroupedList.tsx` - `Info_GroupedListProps`

🔵 **[G-DAR-057]** Core - Info GroupedListGroupProps
THE SYSTEM SHALL `Info_GroupedListGroupProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_GroupedListGroupProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_GroupedList.tsx` - `Info_GroupedListGroupProps`

🔵 **[G-DAR-058]** Core - Info GroupedListItemProps
THE SYSTEM SHALL `Info_GroupedListItemProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_GroupedListItemProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_GroupedList.tsx` - `Info_GroupedListItemProps`

🔵 **[G-DAR-059]** Core - Info MarkdownProps
THE SYSTEM SHALL `Info_MarkdownProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_MarkdownProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Markdown.tsx` - `Info_MarkdownProps`

🔵 **[G-DAR-060]** Core - Info PageProps
THE SYSTEM SHALL `Info_PageProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_PageProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Page.tsx` - `Info_PageProps`

🔵 **[G-DAR-061]** Core - Info PageHeaderProps
THE SYSTEM SHALL `Info_PageHeaderProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_PageHeaderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Page.tsx` - `Info_PageHeaderProps`

🔵 **[G-DAR-062]** Core - Info PageHeroProps
THE SYSTEM SHALL `Info_PageHeroProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_PageHeroProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Page.tsx` - `Info_PageHeroProps`

🔵 **[G-DAR-063]** Core - Info PageContentProps
THE SYSTEM SHALL `Info_PageContentProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_PageContentProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Page.tsx` - `Info_PageContentProps`

🔵 **[G-DAR-064]** Core - Info SectionProps
THE SYSTEM SHALL `Info_SectionProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_SectionProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Section.tsx` - `Info_SectionProps`

🔵 **[G-DAR-065]** Core - Info StatusBadgeProps
THE SYSTEM SHALL `Info_StatusBadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_StatusBadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_StatusBadge.tsx` - `Info_StatusBadgeProps`

🔵 **[G-DAR-066]** Core - Info TableProps
THE SYSTEM SHALL `Info_TableProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_TableProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Table.tsx` - `Info_TableProps`

🔵 **[G-DAR-067]** Core - Info TableRowProps
THE SYSTEM SHALL `Info_TableRowProps` 데이터 구조체를 제공하며, 0 개의 필드로 Info_TableRowProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/Info_Table.tsx` - `Info_TableRowProps`

🔵 **[G-DAR-068]** Core - PermissionRow
THE SYSTEM SHALL `PermissionRow` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionRow 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/PermissionsDataTable.tsx` - `PermissionRow`

🔵 **[G-DAR-069]** Core - ToolRow
THE SYSTEM SHALL `ToolRow` 데이터 구조체를 제공하며, 0 개의 필드로 ToolRow 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/info/ToolsDataTable.tsx` - `ToolRow`

🔵 **[G-DAR-070]** Core - OnboardingState
THE SYSTEM SHALL `OnboardingState` 데이터 구조체를 제공하며, 0 개의 필드로 OnboardingState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/onboarding/OnboardingWizard.tsx` - `OnboardingState`

🔵 **[G-DAR-071]** Core - SessionFilesSectionProps
THE SYSTEM SHALL `SessionFilesSectionProps` 데이터 구조체를 제공하며, 0 개의 필드로 SessionFilesSectionProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/right-sidebar/SessionFilesSection.tsx` - `SessionFilesSectionProps`

🔵 **[G-DAR-072]** Core - SessionMetadataPanelProps
THE SYSTEM SHALL `SessionMetadataPanelProps` 데이터 구조체를 제공하며, 0 개의 필드로 SessionMetadataPanelProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/right-sidebar/SessionMetadataPanel.tsx` - `SessionMetadataPanelProps`

🔵 **[G-DAR-073]** Core - ModelOption
THE SYSTEM SHALL `ModelOption` 데이터 구조체를 제공하며, 0 개의 필드로 ModelOption 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SearchableModelInput.tsx` - `ModelOption`

🔵 **[G-DAR-074]** Core - SearchableModelInputProps
THE SYSTEM SHALL `SearchableModelInputProps` 데이터 구조체를 제공하며, 0 개의 필드로 SearchableModelInputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SearchableModelInput.tsx` - `SearchableModelInputProps`

🔵 **[G-DAR-075]** Core - SettingsCardProps
THE SYSTEM SHALL `SettingsCardProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsCardProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsCard.tsx` - `SettingsCardProps`

🔵 **[G-DAR-076]** Core - SettingsEditRowProps
THE SYSTEM SHALL `SettingsEditRowProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsEditRowProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsEditRow.tsx` - `SettingsEditRowProps`

🔵 **[G-DAR-077]** Core - SettingsInputProps
THE SYSTEM SHALL `SettingsInputProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsInputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsInput.tsx` - `SettingsInputProps`

🔵 **[G-DAR-078]** Core - SettingsMenuSelectOption
THE SYSTEM SHALL `SettingsMenuSelectOption` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsMenuSelectOption 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsMenuSelect.tsx` - `SettingsMenuSelectOption`

🔵 **[G-DAR-079]** Core - SettingsMenuSelectProps
THE SYSTEM SHALL `SettingsMenuSelectProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsMenuSelectProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsMenuSelect.tsx` - `SettingsMenuSelectProps`

🔵 **[G-DAR-080]** Core - SettingsRadioGroupProps
THE SYSTEM SHALL `SettingsRadioGroupProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsRadioGroupProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsRadioGroup.tsx` - `SettingsRadioGroupProps`

🔵 **[G-DAR-081]** Core - SettingsRadioCardProps
THE SYSTEM SHALL `SettingsRadioCardProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsRadioCardProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsRadioGroup.tsx` - `SettingsRadioCardProps`

🔵 **[G-DAR-082]** Core - SettingsRowProps
THE SYSTEM SHALL `SettingsRowProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsRowProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsRow.tsx` - `SettingsRowProps`

🔵 **[G-DAR-083]** Core - SettingsSectionProps
THE SYSTEM SHALL `SettingsSectionProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsSectionProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsSection.tsx` - `SettingsSectionProps`

🔵 **[G-DAR-084]** Core - SettingsSegmentedOption
THE SYSTEM SHALL `SettingsSegmentedOption` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsSegmentedOption 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsSegmentedControl.tsx` - `SettingsSegmentedOption`

🔵 **[G-DAR-085]** Core - SettingsSegmentedControlProps
THE SYSTEM SHALL `SettingsSegmentedControlProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsSegmentedControlProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsSegmentedControl.tsx` - `SettingsSegmentedControlProps`

🔵 **[G-DAR-086]** Core - SettingsSelectOption
THE SYSTEM SHALL `SettingsSelectOption` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsSelectOption 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsSelect.tsx` - `SettingsSelectOption`

🔵 **[G-DAR-087]** Core - SettingsSelectProps
THE SYSTEM SHALL `SettingsSelectProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsSelectProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsSelect.tsx` - `SettingsSelectProps`

🔵 **[G-DAR-088]** Core - SettingsTextareaProps
THE SYSTEM SHALL `SettingsTextareaProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsTextareaProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsTextarea.tsx` - `SettingsTextareaProps`

🔵 **[G-DAR-089]** Core - SettingsToggleProps
THE SYSTEM SHALL `SettingsToggleProps` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsToggleProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/settings/SettingsToggle.tsx` - `SettingsToggleProps`

🔵 **[G-DAR-090]** Core - ShikiCodeEditorProps
THE SYSTEM SHALL `ShikiCodeEditorProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiCodeEditorProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/shiki/ShikiCodeEditor.tsx` - `ShikiCodeEditorProps`

🔵 **[G-DAR-091]** Core - ShikiCodeViewerProps
THE SYSTEM SHALL `ShikiCodeViewerProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiCodeViewerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/shiki/ShikiCodeViewer.tsx` - `ShikiCodeViewerProps`

🔵 **[G-DAR-092]** Core - ShikiDiffViewerProps
THE SYSTEM SHALL `ShikiDiffViewerProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiDiffViewerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/shiki/ShikiDiffViewer.tsx` - `ShikiDiffViewerProps`

🔵 **[G-DAR-093]** Core - BadgeProps
THE SYSTEM SHALL `BadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 BadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/badge.tsx` - `BadgeProps`

🔵 **[G-DAR-094]** Core - ButtonProps
THE SYSTEM SHALL `ButtonProps` 데이터 구조체를 제공하며, 0 개의 필드로 ButtonProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/button.tsx` - `ButtonProps`

🔵 **[G-DAR-095]** Core - EditContext
THE SYSTEM SHALL `EditContext` 데이터 구조체를 제공하며, 0 개의 필드로 EditContext 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `EditContext`

🔵 **[G-DAR-096]** Core - EditConfig
THE SYSTEM SHALL `EditConfig` 데이터 구조체를 제공하며, 0 개의 필드로 EditConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `EditConfig`

🔵 **[G-DAR-097]** Core - SecondaryAction
THE SYSTEM SHALL `SecondaryAction` 데이터 구조체를 제공하며, 0 개의 필드로 SecondaryAction 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `SecondaryAction`

🔵 **[G-DAR-098]** Core - EditPopoverProps
THE SYSTEM SHALL `EditPopoverProps` 데이터 구조체를 제공하며, 0 개의 필드로 EditPopoverProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/EditPopover.tsx` - `EditPopoverProps`

🔵 **[G-DAR-099]** Core - EntityIconProps
THE SYSTEM SHALL `EntityIconProps` 데이터 구조체를 제공하며, 0 개의 필드로 EntityIconProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/entity-icon.tsx` - `EntityIconProps`

🔵 **[G-DAR-100]** Core - LabelBadgeRowProps
THE SYSTEM SHALL `LabelBadgeRowProps` 데이터 구조체를 제공하며, 0 개의 필드로 LabelBadgeRowProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-badge-row.tsx` - `LabelBadgeRowProps`

🔵 **[G-DAR-101]** Core - LabelBadgeProps
THE SYSTEM SHALL `LabelBadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 LabelBadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-badge.tsx` - `LabelBadgeProps`

🔵 **[G-DAR-102]** Core - LabelMenuItem
THE SYSTEM SHALL `LabelMenuItem` 데이터 구조체를 제공하며, 0 개의 필드로 LabelMenuItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-menu.tsx` - `LabelMenuItem`

🔵 **[G-DAR-103]** Core - InlineLabelMenuProps
THE SYSTEM SHALL `InlineLabelMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 InlineLabelMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-menu.tsx` - `InlineLabelMenuProps`

🔵 **[G-DAR-104]** Core - LabelValuePopoverProps
THE SYSTEM SHALL `LabelValuePopoverProps` 데이터 구조체를 제공하며, 0 개의 필드로 LabelValuePopoverProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/label-value-popover.tsx` - `LabelValuePopoverProps`

🔵 **[G-DAR-105]** Core - MentionBadgeProps
THE SYSTEM SHALL `MentionBadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 MentionBadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/mention-badge.tsx` - `MentionBadgeProps`

🔵 **[G-DAR-106]** Core - MentionItem
THE SYSTEM SHALL `MentionItem` 데이터 구조체를 제공하며, 0 개의 필드로 MentionItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/mention-menu.tsx` - `MentionItem`

🔵 **[G-DAR-107]** Core - MentionSection
THE SYSTEM SHALL `MentionSection` 데이터 구조체를 제공하며, 0 개의 필드로 MentionSection 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/mention-menu.tsx` - `MentionSection`

🔵 **[G-DAR-108]** Core - InlineMentionMenuProps
THE SYSTEM SHALL `InlineMentionMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 InlineMentionMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/mention-menu.tsx` - `InlineMentionMenuProps`

🔵 **[G-DAR-109]** Core - MenuComponents
THE SYSTEM SHALL `MenuComponents` 데이터 구조체를 제공하며, 0 개의 필드로 MenuComponents 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/menu-context.tsx` - `MenuComponents`

🔵 **[G-DAR-110]** Core - RichTextInputProps
THE SYSTEM SHALL `RichTextInputProps` 데이터 구조체를 제공하며, 0 개의 필드로 RichTextInputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/rich-text-input.tsx` - `RichTextInputProps`

🔵 **[G-DAR-111]** Core - RichTextInputHandle
THE SYSTEM SHALL `RichTextInputHandle` 데이터 구조체를 제공하며, 0 개의 필드로 RichTextInputHandle 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/rich-text-input.tsx` - `RichTextInputHandle`

🔵 **[G-DAR-112]** Core - InlineSkillMentionProps
THE SYSTEM SHALL `InlineSkillMentionProps` 데이터 구조체를 제공하며, 0 개의 필드로 InlineSkillMentionProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/skill-mention-menu.tsx` - `InlineSkillMentionProps`

🔵 **[G-DAR-113]** Core - SlashCommand
THE SYSTEM SHALL `SlashCommand` 데이터 구조체를 제공하며, 0 개의 필드로 SlashCommand 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/slash-command-menu.tsx` - `SlashCommand`

🔵 **[G-DAR-114]** Core - SlashFolderItem
THE SYSTEM SHALL `SlashFolderItem` 데이터 구조체를 제공하며, 0 개의 필드로 SlashFolderItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/slash-command-menu.tsx` - `SlashFolderItem`

🔵 **[G-DAR-115]** Core - SlashSection
THE SYSTEM SHALL `SlashSection` 데이터 구조체를 제공하며, 0 개의 필드로 SlashSection 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/slash-command-menu.tsx` - `SlashSection`

🔵 **[G-DAR-116]** Core - CommandGroup
THE SYSTEM SHALL `CommandGroup` 데이터 구조체를 제공하며, 0 개의 필드로 CommandGroup 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/slash-command-menu.tsx` - `CommandGroup`

🔵 **[G-DAR-117]** Core - SmartPointerSensor
THE SYSTEM SHALL `SmartPointerSensor` 데이터 구조체를 제공하며, 1 개의 필드로 SmartPointerSensor 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/sortable-list.tsx` - `SmartPointerSensor`

🔵 **[G-DAR-118]** Core - SortableItemData
THE SYSTEM SHALL `SortableItemData` 데이터 구조체를 제공하며, 0 개의 필드로 SortableItemData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/sortable-list.tsx` - `SortableItemData`

🔵 **[G-DAR-119]** Core - SourceStatusIndicatorProps
THE SYSTEM SHALL `SourceStatusIndicatorProps` 데이터 구조체를 제공하며, 0 개의 필드로 SourceStatusIndicatorProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/source-status-indicator.tsx` - `SourceStatusIndicatorProps`

🔵 **[G-DAR-120]** Core - TodoStateMenuProps
THE SYSTEM SHALL `TodoStateMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 TodoStateMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/components/ui/todo-filter-menu.tsx` - `TodoStateMenuProps`

🔵 **[G-DAR-121]** Core - TodoStateConfig
THE SYSTEM SHALL `TodoStateConfig` 데이터 구조체를 제공하며, 0 개의 필드로 TodoStateConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/config/todo-states.tsx` - `TodoStateConfig`

🔵 **[G-DAR-122]** Core - TodoState
THE SYSTEM SHALL `TodoState` 데이터 구조체를 제공하며, 0 개의 필드로 TodoState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/config/todo-states.tsx` - `TodoState`

🔵 **[G-DAR-123]** Core - AppShellContextType
THE SYSTEM SHALL `AppShellContextType` 데이터 구조체를 제공하며, 0 개의 필드로 AppShellContextType 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/context/AppShellContext.tsx` - `AppShellContextType`

🔵 **[G-DAR-124]** Core - StreamingState
THE SYSTEM SHALL `StreamingState` 데이터 구조체를 제공하며, 0 개의 필드로 StreamingState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `StreamingState`

🔵 **[G-DAR-125]** Core - SessionState
THE SYSTEM SHALL `SessionState` 데이터 구조체를 제공하며, 0 개의 필드로 SessionState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionState`

🔵 **[G-DAR-126]** Core - TextDeltaEvent
THE SYSTEM SHALL `TextDeltaEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TextDeltaEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TextDeltaEvent`

🔵 **[G-DAR-127]** Core - TextCompleteEvent
THE SYSTEM SHALL `TextCompleteEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TextCompleteEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TextCompleteEvent`

🔵 **[G-DAR-128]** Core - ToolStartEvent
THE SYSTEM SHALL `ToolStartEvent` 데이터 구조체를 제공하며, 0 개의 필드로 ToolStartEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `ToolStartEvent`

🔵 **[G-DAR-129]** Core - ToolResultEvent
THE SYSTEM SHALL `ToolResultEvent` 데이터 구조체를 제공하며, 0 개의 필드로 ToolResultEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `ToolResultEvent`

🔵 **[G-DAR-130]** Core - CompleteEvent
THE SYSTEM SHALL `CompleteEvent` 데이터 구조체를 제공하며, 0 개의 필드로 CompleteEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `CompleteEvent`

🔵 **[G-DAR-131]** Core - ErrorEvent
THE SYSTEM SHALL `ErrorEvent` 데이터 구조체를 제공하며, 0 개의 필드로 ErrorEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `ErrorEvent`

🔵 **[G-DAR-132]** Core - PermissionRequestEvent
THE SYSTEM SHALL `PermissionRequestEvent` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionRequestEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `PermissionRequestEvent`

🔵 **[G-DAR-133]** Core - SourcesChangedEvent
THE SYSTEM SHALL `SourcesChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SourcesChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SourcesChangedEvent`

🔵 **[G-DAR-134]** Core - LabelsChangedEvent
THE SYSTEM SHALL `LabelsChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 LabelsChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `LabelsChangedEvent`

🔵 **[G-DAR-135]** Core - TodoStateChangedEvent
THE SYSTEM SHALL `TodoStateChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TodoStateChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TodoStateChangedEvent`

🔵 **[G-DAR-136]** Core - SessionFlaggedEvent
THE SYSTEM SHALL `SessionFlaggedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SessionFlaggedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionFlaggedEvent`

🔵 **[G-DAR-137]** Core - SessionUnflaggedEvent
THE SYSTEM SHALL `SessionUnflaggedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SessionUnflaggedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionUnflaggedEvent`

🔵 **[G-DAR-138]** Core - NameChangedEvent
THE SYSTEM SHALL `NameChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 NameChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `NameChangedEvent`

🔵 **[G-DAR-139]** Core - PlanSubmittedEvent
THE SYSTEM SHALL `PlanSubmittedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 PlanSubmittedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `PlanSubmittedEvent`

🔵 **[G-DAR-140]** Core - TypedErrorEvent
THE SYSTEM SHALL `TypedErrorEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TypedErrorEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TypedErrorEvent`

🔵 **[G-DAR-141]** Core - StatusEvent
THE SYSTEM SHALL `StatusEvent` 데이터 구조체를 제공하며, 0 개의 필드로 StatusEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `StatusEvent`

🔵 **[G-DAR-142]** Core - InfoEvent
THE SYSTEM SHALL `InfoEvent` 데이터 구조체를 제공하며, 0 개의 필드로 InfoEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `InfoEvent`

🔵 **[G-DAR-143]** Core - InterruptedEvent
THE SYSTEM SHALL `InterruptedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 InterruptedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `InterruptedEvent`

🔵 **[G-DAR-144]** Core - TitleGeneratedEvent
THE SYSTEM SHALL `TitleGeneratedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TitleGeneratedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TitleGeneratedEvent`

🔵 **[G-DAR-145]** Core - TitleRegeneratingEvent
THE SYSTEM SHALL `TitleRegeneratingEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TitleRegeneratingEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TitleRegeneratingEvent`

🔵 **[G-DAR-146]** Core - AsyncOperationEvent
THE SYSTEM SHALL `AsyncOperationEvent` 데이터 구조체를 제공하며, 0 개의 필드로 AsyncOperationEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `AsyncOperationEvent`

🔵 **[G-DAR-147]** Core - WorkingDirectoryChangedEvent
THE SYSTEM SHALL `WorkingDirectoryChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 WorkingDirectoryChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `WorkingDirectoryChangedEvent`

🔵 **[G-DAR-148]** Core - PermissionModeChangedEvent
THE SYSTEM SHALL `PermissionModeChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionModeChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `PermissionModeChangedEvent`

🔵 **[G-DAR-149]** Core - SessionModelChangedEvent
THE SYSTEM SHALL `SessionModelChangedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SessionModelChangedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionModelChangedEvent`

🔵 **[G-DAR-150]** Core - CredentialRequestEvent
THE SYSTEM SHALL `CredentialRequestEvent` 데이터 구조체를 제공하며, 0 개의 필드로 CredentialRequestEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `CredentialRequestEvent`

🔵 **[G-DAR-151]** Core - TaskBackgroundedEvent
THE SYSTEM SHALL `TaskBackgroundedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TaskBackgroundedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TaskBackgroundedEvent`

🔵 **[G-DAR-152]** Core - ShellBackgroundedEvent
THE SYSTEM SHALL `ShellBackgroundedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 ShellBackgroundedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `ShellBackgroundedEvent`

🔵 **[G-DAR-153]** Core - TaskProgressEvent
THE SYSTEM SHALL `TaskProgressEvent` 데이터 구조체를 제공하며, 0 개의 필드로 TaskProgressEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `TaskProgressEvent`

🔵 **[G-DAR-154]** Core - UserMessageEvent
THE SYSTEM SHALL `UserMessageEvent` 데이터 구조체를 제공하며, 0 개의 필드로 UserMessageEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `UserMessageEvent`

🔵 **[G-DAR-155]** Core - SessionSharedEvent
THE SYSTEM SHALL `SessionSharedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SessionSharedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionSharedEvent`

🔵 **[G-DAR-156]** Core - SessionUnsharedEvent
THE SYSTEM SHALL `SessionUnsharedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SessionUnsharedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SessionUnsharedEvent`

🔵 **[G-DAR-157]** Core - AuthRequestEvent
THE SYSTEM SHALL `AuthRequestEvent` 데이터 구조체를 제공하며, 0 개의 필드로 AuthRequestEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `AuthRequestEvent`

🔵 **[G-DAR-158]** Core - AuthCompletedEvent
THE SYSTEM SHALL `AuthCompletedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 AuthCompletedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `AuthCompletedEvent`

🔵 **[G-DAR-159]** Core - SourceActivatedEvent
THE SYSTEM SHALL `SourceActivatedEvent` 데이터 구조체를 제공하며, 0 개의 필드로 SourceActivatedEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `SourceActivatedEvent`

🔵 **[G-DAR-160]** Core - UsageUpdateEvent
THE SYSTEM SHALL `UsageUpdateEvent` 데이터 구조체를 제공하며, 0 개의 필드로 UsageUpdateEvent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `UsageUpdateEvent`

🔵 **[G-DAR-161]** Core - ProcessResult
THE SYSTEM SHALL `ProcessResult` 데이터 구조체를 제공하며, 0 개의 필드로 ProcessResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/event-processor/types.ts` - `ProcessResult`

🔵 **[G-DAR-162]** Core - UseBackgroundTasksOptions
THE SYSTEM SHALL `UseBackgroundTasksOptions` 데이터 구조체를 제공하며, 0 개의 필드로 UseBackgroundTasksOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useBackgroundTasks.ts` - `UseBackgroundTasksOptions`

🔵 **[G-DAR-163]** Core - UseBackgroundTasksResult
THE SYSTEM SHALL `UseBackgroundTasksResult` 데이터 구조체를 제공하며, 0 개의 필드로 UseBackgroundTasksResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useBackgroundTasks.ts` - `UseBackgroundTasksResult`

🔵 **[G-DAR-164]** Core - UseLabelsResult
THE SYSTEM SHALL `UseLabelsResult` 데이터 구조체를 제공하며, 0 개의 필드로 UseLabelsResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useLabels.ts` - `UseLabelsResult`

🔵 **[G-DAR-165]** Core - SessionOptions
THE SYSTEM SHALL `SessionOptions` 데이터 구조체를 제공하며, 0 개의 필드로 SessionOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useSessionOptions.ts` - `SessionOptions`

🔵 **[G-DAR-166]** Core - UseStatusesResult
THE SYSTEM SHALL `UseStatusesResult` 데이터 구조체를 제공하며, 0 개의 필드로 UseStatusesResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useStatuses.ts` - `UseStatusesResult`

🔵 **[G-DAR-167]** Core - UseViewsResult
THE SYSTEM SHALL `UseViewsResult` 데이터 구조체를 제공하며, 0 개의 필드로 UseViewsResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/hooks/useViews.ts` - `UseViewsResult`

🔵 **[G-DAR-168]** Core - LoadSourceIcon
THE SYSTEM SHALL `loadSourceIcon`함수  (입력: source: : { config: SourceConfig; workspaceId: string })를 통해 데이터를 로드해야 한다 -> : Promise<string | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `loadSourceIcon`

🔵 **[G-DAR-169]** Core - LoadSkillIcon
THE SYSTEM SHALL `loadSkillIcon`함수  (입력: skill: : SkillConfig, workspaceId: : string)를 통해 데이터를 로드해야 한다 -> : Promise<string | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `loadSkillIcon`

🔵 **[G-DAR-170]** Core - UseEntityIconOptions
THE SYSTEM SHALL `UseEntityIconOptions` 데이터 구조체를 제공하며, 0 개의 필드로 UseEntityIconOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/icon-cache.ts` - `UseEntityIconOptions`

🔵 **[G-DAR-171]** Core - ParsedMentions
THE SYSTEM SHALL `ParsedMentions` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedMentions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `ParsedMentions`

🔵 **[G-DAR-172]** Core - MentionMatch
THE SYSTEM SHALL `MentionMatch` 데이터 구조체를 제공하며, 0 개의 필드로 MentionMatch 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/mentions.ts` - `MentionMatch`

🔵 **[G-DAR-173]** Core - NavigatorProps
THE SYSTEM SHALL `NavigatorProps` 데이터 구조체를 제공하며, 0 개의 필드로 NavigatorProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigation-registry.ts` - `NavigatorProps`

🔵 **[G-DAR-174]** Core - DetailsProps
THE SYSTEM SHALL `DetailsProps` 데이터 구조체를 제공하며, 0 개의 필드로 DetailsProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigation-registry.ts` - `DetailsProps`

🔵 **[G-DAR-175]** Core - NavigationData
THE SYSTEM SHALL `NavigationData` 데이터 구조체를 제공하며, 0 개의 필드로 NavigationData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigation-registry.ts` - `NavigationData`

🔵 **[G-DAR-176]** Core - NavigatorConfig
THE SYSTEM SHALL `NavigatorConfig` 데이터 구조체를 제공하며, 0 개의 필드로 NavigatorConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigation-registry.ts` - `NavigatorConfig`

🔵 **[G-DAR-177]** Core - DetailsPageMeta
THE SYSTEM SHALL `DetailsPageMeta` 데이터 구조체를 제공하며, 0 개의 필드로 DetailsPageMeta 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/lib/navigation-registry.ts` - `DetailsPageMeta`

🔵 **[G-DAR-178]** Core - ChatPageProps
THE SYSTEM SHALL `ChatPageProps` 데이터 구조체를 제공하며, 0 개의 필드로 ChatPageProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/pages/ChatPage.tsx` - `ChatPageProps`

🔵 **[G-DAR-179]** Core - PermissionRequestPlaygroundProps
THE SYSTEM SHALL `PermissionRequestPlaygroundProps` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionRequestPlaygroundProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/adapters/input-adapters.tsx` - `PermissionRequestPlaygroundProps`

🔵 **[G-DAR-180]** Core - PropDefinition
THE SYSTEM SHALL `PropDefinition` 데이터 구조체를 제공하며, 0 개의 필드로 PropDefinition 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/registry/types.ts` - `PropDefinition`

🔵 **[G-DAR-181]** Core - ComponentVariant
THE SYSTEM SHALL `ComponentVariant` 데이터 구조체를 제공하며, 0 개의 필드로 ComponentVariant 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/registry/types.ts` - `ComponentVariant`

🔵 **[G-DAR-182]** Core - ComponentEntry
THE SYSTEM SHALL `ComponentEntry` 데이터 구조체를 제공하며, 0 개의 필드로 ComponentEntry 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/registry/types.ts` - `ComponentEntry`

🔵 **[G-DAR-183]** Core - CategoryGroup
THE SYSTEM SHALL `CategoryGroup` 데이터 구조체를 제공하며, 0 개의 필드로 CategoryGroup 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/renderer/playground/registry/types.ts` - `CategoryGroup`

🔵 **[G-DAR-184]** Core - ParsedRoute
THE SYSTEM SHALL `ParsedRoute` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedRoute 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `ParsedRoute`

🔵 **[G-DAR-185]** Core - ParsedCompoundRoute
THE SYSTEM SHALL `ParsedCompoundRoute` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedCompoundRoute 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/route-parser.ts` - `ParsedCompoundRoute`

🔵 **[G-DAR-186]** Core - SkillFile
THE SYSTEM SHALL `SkillFile` 데이터 구조체를 제공하며, 0 개의 필드로 SkillFile 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SkillFile`

🔵 **[G-DAR-187]** Core - SessionFile
THE SYSTEM SHALL `SessionFile` 데이터 구조체를 제공하며, 0 개의 필드로 SessionFile 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SessionFile`

🔵 **[G-DAR-188]** Core - FileSearchResult
THE SYSTEM SHALL `FileSearchResult` 데이터 구조체를 제공하며, 0 개의 필드로 FileSearchResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `FileSearchResult`

🔵 **[G-DAR-189]** Core - OAuthResult
THE SYSTEM SHALL `OAuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `OAuthResult`

🔵 **[G-DAR-190]** Core - McpValidationResult
THE SYSTEM SHALL `McpValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 McpValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `McpValidationResult`

🔵 **[G-DAR-191]** Core - McpToolWithPermission
THE SYSTEM SHALL `McpToolWithPermission` 데이터 구조체를 제공하며, 0 개의 필드로 McpToolWithPermission 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `McpToolWithPermission`

🔵 **[G-DAR-192]** Core - McpToolsResult
THE SYSTEM SHALL `McpToolsResult` 데이터 구조체를 제공하며, 0 개의 필드로 McpToolsResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `McpToolsResult`

🔵 **[G-DAR-193]** Core - SessionSearchMatch
THE SYSTEM SHALL `SessionSearchMatch` 데이터 구조체를 제공하며, 0 개의 필드로 SessionSearchMatch 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SessionSearchMatch`

🔵 **[G-DAR-194]** Core - SessionSearchResult
THE SYSTEM SHALL `SessionSearchResult` 데이터 구조체를 제공하며, 0 개의 필드로 SessionSearchResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SessionSearchResult`

🔵 **[G-DAR-195]** Core - ShareResult
THE SYSTEM SHALL `ShareResult` 데이터 구조체를 제공하며, 0 개의 필드로 ShareResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ShareResult`

🔵 **[G-DAR-196]** Core - RefreshTitleResult
THE SYSTEM SHALL `RefreshTitleResult` 데이터 구조체를 제공하며, 0 개의 필드로 RefreshTitleResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `RefreshTitleResult`

🔵 **[G-DAR-197]** Core - PermissionRequest
THE SYSTEM SHALL `PermissionRequest` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `PermissionRequest`

🔵 **[G-DAR-198]** Core - CredentialResponse
THE SYSTEM SHALL `CredentialResponse` 데이터 구조체를 제공하며, 0 개의 필드로 CredentialResponse 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `CredentialResponse`

🔵 **[G-DAR-199]** Core - PlanStep
THE SYSTEM SHALL `PlanStep` 데이터 구조체를 제공하며, 0 개의 필드로 PlanStep 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `PlanStep`

🔵 **[G-DAR-200]** Core - Plan
THE SYSTEM SHALL `Plan` 데이터 구조체를 제공하며, 0 개의 필드로 Plan 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `Plan`

🔵 **[G-DAR-201]** Core - GitBashStatus
THE SYSTEM SHALL `GitBashStatus` 데이터 구조체를 제공하며, 0 개의 필드로 GitBashStatus 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `GitBashStatus`

🔵 **[G-DAR-202]** Core - OnboardingSaveResult
THE SYSTEM SHALL `OnboardingSaveResult` 데이터 구조체를 제공하며, 0 개의 필드로 OnboardingSaveResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `OnboardingSaveResult`

🔵 **[G-DAR-203]** Core - FileAttachment
THE SYSTEM SHALL `FileAttachment` 데이터 구조체를 제공하며, 0 개의 필드로 FileAttachment 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `FileAttachment`

🔵 **[G-DAR-204]** Core - Session
THE SYSTEM SHALL `Session` 데이터 구조체를 제공하며, 0 개의 필드로 Session 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `Session`

🔵 **[G-DAR-205]** Core - CreateSessionOptions
THE SYSTEM SHALL `CreateSessionOptions` 데이터 구조체를 제공하며, 0 개의 필드로 CreateSessionOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `CreateSessionOptions`

🔵 **[G-DAR-206]** Core - SendMessageOptions
THE SYSTEM SHALL `SendMessageOptions` 데이터 구조체를 제공하며, 0 개의 필드로 SendMessageOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SendMessageOptions`

🔵 **[G-DAR-207]** Core - NewChatActionParams
THE SYSTEM SHALL `NewChatActionParams` 데이터 구조체를 제공하며, 0 개의 필드로 NewChatActionParams 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `NewChatActionParams`

🔵 **[G-DAR-208]** Core - ToolIconMapping
THE SYSTEM SHALL `ToolIconMapping` 데이터 구조체를 제공하며, 0 개의 필드로 ToolIconMapping 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ToolIconMapping`

🔵 **[G-DAR-209]** Core - ElectronAPI
THE SYSTEM SHALL `ElectronAPI` 데이터 구조체를 제공하며, 0 개의 필드로 ElectronAPI 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ElectronAPI`

🔵 **[G-DAR-210]** Core - ClaudeOAuthResult
THE SYSTEM SHALL `ClaudeOAuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 ClaudeOAuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ClaudeOAuthResult`

🔵 **[G-DAR-211]** Core - ApiSetupInfo
THE SYSTEM SHALL `ApiSetupInfo` 데이터 구조체를 제공하며, 0 개의 필드로 ApiSetupInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ApiSetupInfo`

🔵 **[G-DAR-212]** Core - UpdateInfo
THE SYSTEM SHALL `UpdateInfo` 데이터 구조체를 제공하며, 0 개의 필드로 UpdateInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `UpdateInfo`

🔵 **[G-DAR-213]** Core - WorkspaceSettings
THE SYSTEM SHALL `WorkspaceSettings` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceSettings 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `WorkspaceSettings`

🔵 **[G-DAR-214]** Core - DeepLinkNavigation
THE SYSTEM SHALL `DeepLinkNavigation` 데이터 구조체를 제공하며, 0 개의 필드로 DeepLinkNavigation 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `DeepLinkNavigation`

🔵 **[G-DAR-215]** Core - ChatsNavigationState
THE SYSTEM SHALL `ChatsNavigationState` 데이터 구조체를 제공하며, 0 개의 필드로 ChatsNavigationState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `ChatsNavigationState`

🔵 **[G-DAR-216]** Core - SourceFilter
THE SYSTEM SHALL `SourceFilter` 데이터 구조체를 제공하며, 0 개의 필드로 SourceFilter 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SourceFilter`

🔵 **[G-DAR-217]** Core - SourcesNavigationState
THE SYSTEM SHALL `SourcesNavigationState` 데이터 구조체를 제공하며, 0 개의 필드로 SourcesNavigationState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SourcesNavigationState`

🔵 **[G-DAR-218]** Core - SettingsNavigationState
THE SYSTEM SHALL `SettingsNavigationState` 데이터 구조체를 제공하며, 0 개의 필드로 SettingsNavigationState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SettingsNavigationState`

🔵 **[G-DAR-219]** Core - SkillsNavigationState
THE SYSTEM SHALL `SkillsNavigationState` 데이터 구조체를 제공하며, 0 개의 필드로 SkillsNavigationState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/apps/electron/src/shared/types.ts` - `SkillsNavigationState`

🔵 **[G-DAR-220]** Core - ToolDisplayMeta
THE SYSTEM SHALL `ToolDisplayMeta` 데이터 구조체를 제공하며, 0 개의 필드로 ToolDisplayMeta 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `ToolDisplayMeta`

🔵 **[G-DAR-221]** Core - MessageAttachment
THE SYSTEM SHALL `MessageAttachment` 데이터 구조체를 제공하며, 0 개의 필드로 MessageAttachment 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `MessageAttachment`

🔵 **[G-DAR-222]** Core - ContentBadge
THE SYSTEM SHALL `ContentBadge` 데이터 구조체를 제공하며, 0 개의 필드로 ContentBadge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `ContentBadge`

🔵 **[G-DAR-223]** Core - StoredAttachment
THE SYSTEM SHALL `StoredAttachment` 데이터 구조체를 제공하며, 0 개의 필드로 StoredAttachment 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `StoredAttachment`

🔵 **[G-DAR-224]** Core - Message
THE SYSTEM SHALL `Message` 데이터 구조체를 제공하며, 0 개의 필드로 Message 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `Message`

🔵 **[G-DAR-225]** Core - StoredMessage
THE SYSTEM SHALL `StoredMessage` 데이터 구조체를 제공하며, 0 개의 필드로 StoredMessage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `StoredMessage`

🔵 **[G-DAR-226]** Core - TokenUsage
THE SYSTEM SHALL `TokenUsage` 데이터 구조체를 제공하며, 0 개의 필드로 TokenUsage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `TokenUsage`

🔵 **[G-DAR-227]** Core - RecoveryAction
THE SYSTEM SHALL `RecoveryAction` 데이터 구조체를 제공하며, 0 개의 필드로 RecoveryAction 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `RecoveryAction`

🔵 **[G-DAR-228]** Core - TypedError
THE SYSTEM SHALL `TypedError` 데이터 구조체를 제공하며, 0 개의 필드로 TypedError 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `TypedError`

🔵 **[G-DAR-229]** Core - PermissionRequest
THE SYSTEM SHALL `PermissionRequest` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `PermissionRequest`

🔵 **[G-DAR-230]** Core - AgentEventUsage
THE SYSTEM SHALL `AgentEventUsage` 데이터 구조체를 제공하며, 0 개의 필드로 AgentEventUsage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/message.ts` - `AgentEventUsage`

🔵 **[G-DAR-231]** Core - Session
THE SYSTEM SHALL `Session` 데이터 구조체를 제공하며, 0 개의 필드로 Session 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/session.ts` - `Session`

🔵 **[G-DAR-232]** Core - StoredSession
THE SYSTEM SHALL `StoredSession` 데이터 구조체를 제공하며, 0 개의 필드로 StoredSession 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/session.ts` - `StoredSession`

🔵 **[G-DAR-233]** Core - SessionMetadata
THE SYSTEM SHALL `SessionMetadata` 데이터 구조체를 제공하며, 0 개의 필드로 SessionMetadata 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/session.ts` - `SessionMetadata`

🔵 **[G-DAR-234]** Core - Workspace
THE SYSTEM SHALL `Workspace` 데이터 구조체를 제공하며, 0 개의 필드로 Workspace 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/workspace.ts` - `Workspace`

🔵 **[G-DAR-235]** Core - OAuthCredentials
THE SYSTEM SHALL `OAuthCredentials` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthCredentials 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/workspace.ts` - `OAuthCredentials`

🔵 **[G-DAR-236]** Core - StoredConfig
THE SYSTEM SHALL `StoredConfig` 데이터 구조체를 제공하며, 0 개의 필드로 StoredConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/core/src/types/workspace.ts` - `StoredConfig`

🔵 **[G-DAR-237]** Core - Sample
THE SYSTEM SHALL `Sample` 데이터 구조체를 제공하며, 0 개의 필드로 Sample 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/samples-data.ts` - `Sample`

🔵 **[G-DAR-238]** Core - AsciiRenderOptions
THE SYSTEM SHALL `AsciiRenderOptions` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiRenderOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/index.ts` - `AsciiRenderOptions`

🔵 **[G-DAR-239]** Core - GridCoord
THE SYSTEM SHALL `GridCoord` 데이터 구조체를 제공하며, 0 개의 필드로 GridCoord 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `GridCoord`

🔵 **[G-DAR-240]** Core - DrawingCoord
THE SYSTEM SHALL `DrawingCoord` 데이터 구조체를 제공하며, 0 개의 필드로 DrawingCoord 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `DrawingCoord`

🔵 **[G-DAR-241]** Core - Direction
THE SYSTEM SHALL `Direction` 데이터 구조체를 제공하며, 0 개의 필드로 Direction 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `Direction`

🔵 **[G-DAR-242]** Core - AsciiNode
THE SYSTEM SHALL `AsciiNode` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiNode`

🔵 **[G-DAR-243]** Core - AsciiStyleClass
THE SYSTEM SHALL `AsciiStyleClass` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiStyleClass 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiStyleClass`

🔵 **[G-DAR-244]** Core - AsciiEdge
THE SYSTEM SHALL `AsciiEdge` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiEdge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiEdge`

🔵 **[G-DAR-245]** Core - AsciiSubgraph
THE SYSTEM SHALL `AsciiSubgraph` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiSubgraph 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiSubgraph`

🔵 **[G-DAR-246]** Core - AsciiConfig
THE SYSTEM SHALL `AsciiConfig` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiConfig`

🔵 **[G-DAR-247]** Core - AsciiGraph
THE SYSTEM SHALL `AsciiGraph` 데이터 구조체를 제공하며, 0 개의 필드로 AsciiGraph 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/ascii/types.ts` - `AsciiGraph`

🔵 **[G-DAR-248]** Core - ClassDiagram
THE SYSTEM SHALL `ClassDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 ClassDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `ClassDiagram`

🔵 **[G-DAR-249]** Core - ClassNode
THE SYSTEM SHALL `ClassNode` 데이터 구조체를 제공하며, 0 개의 필드로 ClassNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `ClassNode`

🔵 **[G-DAR-250]** Core - ClassMember
THE SYSTEM SHALL `ClassMember` 데이터 구조체를 제공하며, 0 개의 필드로 ClassMember 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `ClassMember`

🔵 **[G-DAR-251]** Core - ClassRelationship
THE SYSTEM SHALL `ClassRelationship` 데이터 구조체를 제공하며, 0 개의 필드로 ClassRelationship 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `ClassRelationship`

🔵 **[G-DAR-252]** Core - ClassNamespace
THE SYSTEM SHALL `ClassNamespace` 데이터 구조체를 제공하며, 0 개의 필드로 ClassNamespace 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `ClassNamespace`

🔵 **[G-DAR-253]** Core - PositionedClassDiagram
THE SYSTEM SHALL `PositionedClassDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedClassDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `PositionedClassDiagram`

🔵 **[G-DAR-254]** Core - PositionedClassNode
THE SYSTEM SHALL `PositionedClassNode` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedClassNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `PositionedClassNode`

🔵 **[G-DAR-255]** Core - PositionedClassRelationship
THE SYSTEM SHALL `PositionedClassRelationship` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedClassRelationship 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/class/types.ts` - `PositionedClassRelationship`

🔵 **[G-DAR-256]** Core - NodeRect
THE SYSTEM SHALL `NodeRect` 데이터 구조체를 제공하며, 0 개의 필드로 NodeRect 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/dagre-adapter.ts` - `NodeRect`

🔵 **[G-DAR-257]** Core - ErDiagram
THE SYSTEM SHALL `ErDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 ErDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `ErDiagram`

🔵 **[G-DAR-258]** Core - ErEntity
THE SYSTEM SHALL `ErEntity` 데이터 구조체를 제공하며, 0 개의 필드로 ErEntity 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `ErEntity`

🔵 **[G-DAR-259]** Core - ErAttribute
THE SYSTEM SHALL `ErAttribute` 데이터 구조체를 제공하며, 0 개의 필드로 ErAttribute 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `ErAttribute`

🔵 **[G-DAR-260]** Core - ErRelationship
THE SYSTEM SHALL `ErRelationship` 데이터 구조체를 제공하며, 0 개의 필드로 ErRelationship 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `ErRelationship`

🔵 **[G-DAR-261]** Core - PositionedErDiagram
THE SYSTEM SHALL `PositionedErDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedErDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `PositionedErDiagram`

🔵 **[G-DAR-262]** Core - PositionedErEntity
THE SYSTEM SHALL `PositionedErEntity` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedErEntity 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `PositionedErEntity`

🔵 **[G-DAR-263]** Core - PositionedErRelationship
THE SYSTEM SHALL `PositionedErRelationship` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedErRelationship 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/er/types.ts` - `PositionedErRelationship`

🔵 **[G-DAR-264]** Core - SequenceDiagram
THE SYSTEM SHALL `SequenceDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 SequenceDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `SequenceDiagram`

🔵 **[G-DAR-265]** Core - Actor
THE SYSTEM SHALL `Actor` 데이터 구조체를 제공하며, 0 개의 필드로 Actor 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Actor`

🔵 **[G-DAR-266]** Core - Message
THE SYSTEM SHALL `Message` 데이터 구조체를 제공하며, 0 개의 필드로 Message 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Message`

🔵 **[G-DAR-267]** Core - Block
THE SYSTEM SHALL `Block` 데이터 구조체를 제공하며, 0 개의 필드로 Block 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Block`

🔵 **[G-DAR-268]** Core - Note
THE SYSTEM SHALL `Note` 데이터 구조체를 제공하며, 0 개의 필드로 Note 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Note`

🔵 **[G-DAR-269]** Core - PositionedSequenceDiagram
THE SYSTEM SHALL `PositionedSequenceDiagram` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedSequenceDiagram 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `PositionedSequenceDiagram`

🔵 **[G-DAR-270]** Core - PositionedActor
THE SYSTEM SHALL `PositionedActor` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedActor 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `PositionedActor`

🔵 **[G-DAR-271]** Core - Lifeline
THE SYSTEM SHALL `Lifeline` 데이터 구조체를 제공하며, 0 개의 필드로 Lifeline 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Lifeline`

🔵 **[G-DAR-272]** Core - PositionedMessage
THE SYSTEM SHALL `PositionedMessage` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedMessage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `PositionedMessage`

🔵 **[G-DAR-273]** Core - Activation
THE SYSTEM SHALL `Activation` 데이터 구조체를 제공하며, 0 개의 필드로 Activation 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `Activation`

🔵 **[G-DAR-274]** Core - PositionedBlock
THE SYSTEM SHALL `PositionedBlock` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedBlock 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `PositionedBlock`

🔵 **[G-DAR-275]** Core - PositionedNote
THE SYSTEM SHALL `PositionedNote` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedNote 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/sequence/types.ts` - `PositionedNote`

🔵 **[G-DAR-276]** Core - DiagramColors
THE SYSTEM SHALL `DiagramColors` 데이터 구조체를 제공하며, 0 개의 필드로 DiagramColors 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/theme.ts` - `DiagramColors`

🔵 **[G-DAR-277]** Core - MermaidGraph
THE SYSTEM SHALL `MermaidGraph` 데이터 구조체를 제공하며, 0 개의 필드로 MermaidGraph 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `MermaidGraph`

🔵 **[G-DAR-278]** Core - MermaidNode
THE SYSTEM SHALL `MermaidNode` 데이터 구조체를 제공하며, 0 개의 필드로 MermaidNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `MermaidNode`

🔵 **[G-DAR-279]** Core - MermaidEdge
THE SYSTEM SHALL `MermaidEdge` 데이터 구조체를 제공하며, 0 개의 필드로 MermaidEdge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `MermaidEdge`

🔵 **[G-DAR-280]** Core - MermaidSubgraph
THE SYSTEM SHALL `MermaidSubgraph` 데이터 구조체를 제공하며, 0 개의 필드로 MermaidSubgraph 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `MermaidSubgraph`

🔵 **[G-DAR-281]** Core - PositionedGraph
THE SYSTEM SHALL `PositionedGraph` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedGraph 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `PositionedGraph`

🔵 **[G-DAR-282]** Core - PositionedNode
THE SYSTEM SHALL `PositionedNode` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `PositionedNode`

🔵 **[G-DAR-283]** Core - PositionedEdge
THE SYSTEM SHALL `PositionedEdge` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedEdge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `PositionedEdge`

🔵 **[G-DAR-284]** Core - Point
THE SYSTEM SHALL `Point` 데이터 구조체를 제공하며, 0 개의 필드로 Point 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `Point`

🔵 **[G-DAR-285]** Core - PositionedGroup
THE SYSTEM SHALL `PositionedGroup` 데이터 구조체를 제공하며, 0 개의 필드로 PositionedGroup 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `PositionedGroup`

🔵 **[G-DAR-286]** Core - RenderOptions
THE SYSTEM SHALL `RenderOptions` 데이터 구조체를 제공하며, 0 개의 필드로 RenderOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/mermaid/src/types.ts` - `RenderOptions`

🔵 **[G-DAR-287]** Core - BashValidationResult
THE SYSTEM SHALL `BashValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 BashValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/bash-validator.ts` - `BashValidationResult`

🔵 **[G-DAR-288]** Core - SubcommandResult
THE SYSTEM SHALL `SubcommandResult` 데이터 구조체를 제공하며, 0 개의 필드로 SubcommandResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/bash-validator.ts` - `SubcommandResult`

🔵 **[G-DAR-289]** Core - RecoveryMessage
THE SYSTEM SHALL `RecoveryMessage` 데이터 구조체를 제공하며, 0 개의 필드로 RecoveryMessage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `RecoveryMessage`

🔵 **[G-DAR-290]** Core - CraftAgentConfig
THE SYSTEM SHALL `CraftAgentConfig` 데이터 구조체를 제공하며, 0 개의 필드로 CraftAgentConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `CraftAgentConfig`

🔵 **[G-DAR-291]** Core - CraftAgent
THE SYSTEM SHALL `CraftAgent` 데이터 구조체를 제공하며, 35 개의 필드로 CraftAgent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/craft-agent.ts` - `CraftAgent`

🔵 **[G-DAR-292]** Core - DiagnosticResult
THE SYSTEM SHALL `DiagnosticResult` 데이터 구조체를 제공하며, 0 개의 필드로 DiagnosticResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/diagnostics.ts` - `DiagnosticResult`

🔵 **[G-DAR-293]** Core - RecoveryAction
THE SYSTEM SHALL `RecoveryAction` 데이터 구조체를 제공하며, 0 개의 필드로 RecoveryAction 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/errors.ts` - `RecoveryAction`

🔵 **[G-DAR-294]** Core - AgentError
THE SYSTEM SHALL `AgentError` 데이터 구조체를 제공하며, 0 개의 필드로 AgentError 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/errors.ts` - `AgentError`

🔵 **[G-DAR-295]** Core - ModeState
THE SYSTEM SHALL `ModeState` 데이터 구조체를 제공하며, 0 개의 필드로 ModeState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `ModeState`

🔵 **[G-DAR-296]** Core - ModeCallbacks
THE SYSTEM SHALL `ModeCallbacks` 데이터 구조체를 제공하며, 0 개의 필드로 ModeCallbacks 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `ModeCallbacks`

🔵 **[G-DAR-297]** Core - RelevantPatternInfo
THE SYSTEM SHALL `RelevantPatternInfo` 데이터 구조체를 제공하며, 0 개의 필드로 RelevantPatternInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-manager.ts` - `RelevantPatternInfo`

🔵 **[G-DAR-298]** Core - CompiledApiEndpointRule
THE SYSTEM SHALL `CompiledApiEndpointRule` 데이터 구조체를 제공하며, 0 개의 필드로 CompiledApiEndpointRule 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-types.ts` - `CompiledApiEndpointRule`

🔵 **[G-DAR-299]** Core - CompiledBashPattern
THE SYSTEM SHALL `CompiledBashPattern` 데이터 구조체를 제공하며, 0 개의 필드로 CompiledBashPattern 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-types.ts` - `CompiledBashPattern`

🔵 **[G-DAR-300]** Core - MismatchAnalysis
THE SYSTEM SHALL `MismatchAnalysis` 데이터 구조체를 제공하며, 0 개의 필드로 MismatchAnalysis 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-types.ts` - `MismatchAnalysis`

🔵 **[G-DAR-301]** Core - PermissionPaths
THE SYSTEM SHALL `PermissionPaths` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionPaths 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-types.ts` - `PermissionPaths`

🔵 **[G-DAR-302]** Core - ModeConfig
THE SYSTEM SHALL `ModeConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ModeConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/mode-types.ts` - `ModeConfig`

🔵 **[G-DAR-303]** Core - PatternWithComment
THE SYSTEM SHALL `PatternWithComment` 데이터 구조체를 제공하며, 0 개의 필드로 PatternWithComment 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `PatternWithComment`

🔵 **[G-DAR-304]** Core - PermissionsCustomConfig
THE SYSTEM SHALL `PermissionsCustomConfig` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionsCustomConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `PermissionsCustomConfig`

🔵 **[G-DAR-305]** Core - MergedPermissionsConfig
THE SYSTEM SHALL `MergedPermissionsConfig` 데이터 구조체를 제공하며, 0 개의 필드로 MergedPermissionsConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `MergedPermissionsConfig`

🔵 **[G-DAR-306]** Core - PermissionsContext
THE SYSTEM SHALL `PermissionsContext` 데이터 구조체를 제공하며, 0 개의 필드로 PermissionsContext 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/permissions-config.ts` - `PermissionsContext`

🔵 **[G-DAR-307]** Core - PlanStep
THE SYSTEM SHALL `PlanStep` 데이터 구조체를 제공하며, 0 개의 필드로 PlanStep 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanStep`

🔵 **[G-DAR-308]** Core - Plan
THE SYSTEM SHALL `Plan` 데이터 구조체를 제공하며, 0 개의 필드로 Plan 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `Plan`

🔵 **[G-DAR-309]** Core - PlanRefinementEntry
THE SYSTEM SHALL `PlanRefinementEntry` 데이터 구조체를 제공하며, 0 개의 필드로 PlanRefinementEntry 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanRefinementEntry`

🔵 **[G-DAR-310]** Core - PlanRefinementRequest
THE SYSTEM SHALL `PlanRefinementRequest` 데이터 구조체를 제공하며, 0 개의 필드로 PlanRefinementRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanRefinementRequest`

🔵 **[G-DAR-311]** Core - PlanModeOptions
THE SYSTEM SHALL `PlanModeOptions` 데이터 구조체를 제공하며, 0 개의 필드로 PlanModeOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanModeOptions`

🔵 **[G-DAR-312]** Core - PlanSuggestion
THE SYSTEM SHALL `PlanSuggestion` 데이터 구조체를 제공하며, 0 개의 필드로 PlanSuggestion 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanSuggestion`

🔵 **[G-DAR-313]** Core - PlanReviewRequest
THE SYSTEM SHALL `PlanReviewRequest` 데이터 구조체를 제공하며, 0 개의 필드로 PlanReviewRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/plan-types.ts` - `PlanReviewRequest`

🔵 **[G-DAR-314]** Core - CredentialAuthRequest
THE SYSTEM SHALL `CredentialAuthRequest` 데이터 구조체를 제공하며, 0 개의 필드로 CredentialAuthRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `CredentialAuthRequest`

🔵 **[G-DAR-315]** Core - McpOAuthAuthRequest
THE SYSTEM SHALL `McpOAuthAuthRequest` 데이터 구조체를 제공하며, 0 개의 필드로 McpOAuthAuthRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `McpOAuthAuthRequest`

🔵 **[G-DAR-316]** Core - GoogleOAuthAuthRequest
THE SYSTEM SHALL `GoogleOAuthAuthRequest` 데이터 구조체를 제공하며, 0 개의 필드로 GoogleOAuthAuthRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `GoogleOAuthAuthRequest`

🔵 **[G-DAR-317]** Core - SlackOAuthAuthRequest
THE SYSTEM SHALL `SlackOAuthAuthRequest` 데이터 구조체를 제공하며, 0 개의 필드로 SlackOAuthAuthRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `SlackOAuthAuthRequest`

🔵 **[G-DAR-318]** Core - MicrosoftOAuthAuthRequest
THE SYSTEM SHALL `MicrosoftOAuthAuthRequest` 데이터 구조체를 제공하며, 0 개의 필드로 MicrosoftOAuthAuthRequest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `MicrosoftOAuthAuthRequest`

🔵 **[G-DAR-319]** Core - AuthResult
THE SYSTEM SHALL `AuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 AuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `AuthResult`

🔵 **[G-DAR-320]** Core - SessionScopedToolCallbacks
THE SYSTEM SHALL `SessionScopedToolCallbacks` 데이터 구조체를 제공하며, 0 개의 필드로 SessionScopedToolCallbacks 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/session-scoped-tools.ts` - `SessionScopedToolCallbacks`

🔵 **[G-DAR-321]** Core - ThinkingLevelDefinition
THE SYSTEM SHALL `ThinkingLevelDefinition` 데이터 구조체를 제공하며, 0 개의 필드로 ThinkingLevelDefinition 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/thinking-levels.ts` - `ThinkingLevelDefinition`

🔵 **[G-DAR-322]** Core - ToolEntry
THE SYSTEM SHALL `ToolEntry` 데이터 구조체를 제공하며, 0 개의 필드로 ToolEntry 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `ToolEntry`

🔵 **[G-DAR-323]** Core - ToolIndex
THE SYSTEM SHALL `ToolIndex` 데이터 구조체를 제공하며, 1 개의 필드로 ToolIndex 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `ToolIndex`

🔵 **[G-DAR-324]** Core - ToolUseBlock
THE SYSTEM SHALL `ToolUseBlock` 데이터 구조체를 제공하며, 0 개의 필드로 ToolUseBlock 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `ToolUseBlock`

🔵 **[G-DAR-325]** Core - ToolResultBlock
THE SYSTEM SHALL `ToolResultBlock` 데이터 구조체를 제공하며, 0 개의 필드로 ToolResultBlock 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `ToolResultBlock`

🔵 **[G-DAR-326]** Core - TextBlock
THE SYSTEM SHALL `TextBlock` 데이터 구조체를 제공하며, 0 개의 필드로 TextBlock 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/agent/tool-matching.ts` - `TextBlock`

🔵 **[G-DAR-327]** Core - CallbackPayload
THE SYSTEM SHALL `CallbackPayload` 데이터 구조체를 제공하며, 0 개의 필드로 CallbackPayload 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/callback-server.ts` - `CallbackPayload`

🔵 **[G-DAR-328]** Core - CallbackServer
THE SYSTEM SHALL `CallbackServer` 데이터 구조체를 제공하며, 0 개의 필드로 CallbackServer 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/callback-server.ts` - `CallbackServer`

🔵 **[G-DAR-329]** Core - CreateCallbackServerOptions
THE SYSTEM SHALL `CreateCallbackServerOptions` 데이터 구조체를 제공하며, 0 개의 필드로 CreateCallbackServerOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/callback-server.ts` - `CreateCallbackServerOptions`

🔵 **[G-DAR-330]** Core - ClaudeTokens
THE SYSTEM SHALL `ClaudeTokens` 데이터 구조체를 제공하며, 0 개의 필드로 ClaudeTokens 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `ClaudeTokens`

🔵 **[G-DAR-331]** Core - ClaudeOAuthState
THE SYSTEM SHALL `ClaudeOAuthState` 데이터 구조체를 제공하며, 0 개의 필드로 ClaudeOAuthState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-oauth.ts` - `ClaudeOAuthState`

🔵 **[G-DAR-332]** Core - ClaudeOAuthCredential
THE SYSTEM SHALL `ClaudeOAuthCredential` 데이터 구조체를 제공하며, 0 개의 필드로 ClaudeOAuthCredential 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/claude-token.ts` - `ClaudeOAuthCredential`

🔵 **[G-DAR-333]** Core - GoogleOAuthOptions
THE SYSTEM SHALL `GoogleOAuthOptions` 데이터 구조체를 제공하며, 0 개의 필드로 GoogleOAuthOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/google-oauth.ts` - `GoogleOAuthOptions`

🔵 **[G-DAR-334]** Core - GoogleOAuthResult
THE SYSTEM SHALL `GoogleOAuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 GoogleOAuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/google-oauth.ts` - `GoogleOAuthResult`

🔵 **[G-DAR-335]** Core - MicrosoftOAuthOptions
THE SYSTEM SHALL `MicrosoftOAuthOptions` 데이터 구조체를 제공하며, 0 개의 필드로 MicrosoftOAuthOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/microsoft-oauth.ts` - `MicrosoftOAuthOptions`

🔵 **[G-DAR-336]** Core - MicrosoftOAuthResult
THE SYSTEM SHALL `MicrosoftOAuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 MicrosoftOAuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/microsoft-oauth.ts` - `MicrosoftOAuthResult`

🔵 **[G-DAR-337]** Core - OAuthConfig
THE SYSTEM SHALL `OAuthConfig` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/oauth.ts` - `OAuthConfig`

🔵 **[G-DAR-338]** Core - OAuthTokens
THE SYSTEM SHALL `OAuthTokens` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthTokens 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/oauth.ts` - `OAuthTokens`

🔵 **[G-DAR-339]** Core - OAuthCallbacks
THE SYSTEM SHALL `OAuthCallbacks` 데이터 구조체를 제공하며, 0 개의 필드로 OAuthCallbacks 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/oauth.ts` - `OAuthCallbacks`

🔵 **[G-DAR-340]** Core - CraftOAuth
THE SYSTEM SHALL `CraftOAuth` 데이터 구조체를 제공하며, 3 개의 필드로 CraftOAuth 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/oauth.ts` - `CraftOAuth`

🔵 **[G-DAR-341]** Core - PKCEChallenge
THE SYSTEM SHALL `PKCEChallenge` 데이터 구조체를 제공하며, 0 개의 필드로 PKCEChallenge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/pkce.ts` - `PKCEChallenge`

🔵 **[G-DAR-342]** Core - SlackOAuthOptions
THE SYSTEM SHALL `SlackOAuthOptions` 데이터 구조체를 제공하며, 0 개의 필드로 SlackOAuthOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/slack-oauth.ts` - `SlackOAuthOptions`

🔵 **[G-DAR-343]** Core - SlackOAuthResult
THE SYSTEM SHALL `SlackOAuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 SlackOAuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/slack-oauth.ts` - `SlackOAuthResult`

🔵 **[G-DAR-344]** Core - MigrationInfo
THE SYSTEM SHALL `MigrationInfo` 데이터 구조체를 제공하며, 0 개의 필드로 MigrationInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `MigrationInfo`

🔵 **[G-DAR-345]** Core - TokenResult
THE SYSTEM SHALL `TokenResult` 데이터 구조체를 제공하며, 0 개의 필드로 TokenResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `TokenResult`

🔵 **[G-DAR-346]** Core - AuthState
THE SYSTEM SHALL `AuthState` 데이터 구조체를 제공하며, 0 개의 필드로 AuthState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `AuthState`

🔵 **[G-DAR-347]** Core - SetupNeeds
THE SYSTEM SHALL `SetupNeeds` 데이터 구조체를 제공하며, 0 개의 필드로 SetupNeeds 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/state.ts` - `SetupNeeds`

🔵 **[G-DAR-348]** Core - AuthState
THE SYSTEM SHALL `AuthState` 데이터 구조체를 제공하며, 0 개의 필드로 AuthState 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/types.ts` - `AuthState`

🔵 **[G-DAR-349]** Core - SetupNeeds
THE SYSTEM SHALL `SetupNeeds` 데이터 구조체를 제공하며, 0 개의 필드로 SetupNeeds 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/auth/types.ts` - `SetupNeeds`

🔵 **[G-DAR-350]** Core - ParsedSystemColor
THE SYSTEM SHALL `ParsedSystemColor` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedSystemColor 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/resolve.ts` - `ParsedSystemColor`

🔵 **[G-DAR-351]** Core - CustomColor
THE SYSTEM SHALL `CustomColor` 데이터 구조체를 제공하며, 0 개의 필드로 CustomColor 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/colors/types.ts` - `CustomColor`

🔵 **[G-DAR-352]** Core - ConfigDefaults
THE SYSTEM SHALL `ConfigDefaults` 데이터 구조체를 제공하며, 0 개의 필드로 ConfigDefaults 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/config-defaults-schema.ts` - `ConfigDefaults`

🔵 **[G-DAR-353]** Core - ModelDefinition
THE SYSTEM SHALL `ModelDefinition` 데이터 구조체를 제공하며, 0 개의 필드로 ModelDefinition 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/models.ts` - `ModelDefinition`

🔵 **[G-DAR-354]** Core - LoadPreferences
THE SYSTEM SHALL `loadPreferences`함수 를 통해 데이터를 로드해야 한다 -> : UserPreferences
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `loadPreferences`

🔵 **[G-DAR-355]** Core - SavePreferences
THE SYSTEM SHALL `savePreferences`함수  (입력: prefs: : UserPreferences)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `savePreferences`

🔵 **[G-DAR-356]** Core - UserLocation
THE SYSTEM SHALL `UserLocation` 데이터 구조체를 제공하며, 0 개의 필드로 UserLocation 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `UserLocation`

🔵 **[G-DAR-357]** Core - DiffViewerPreferences
THE SYSTEM SHALL `DiffViewerPreferences` 데이터 구조체를 제공하며, 0 개의 필드로 DiffViewerPreferences 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `DiffViewerPreferences`

🔵 **[G-DAR-358]** Core - UserPreferences
THE SYSTEM SHALL `UserPreferences` 데이터 구조체를 제공하며, 0 개의 필드로 UserPreferences 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/preferences.ts` - `UserPreferences`

🔵 **[G-DAR-359]** Core - LoadConfigDefaults
THE SYSTEM SHALL `loadConfigDefaults`함수 를 통해 데이터를 로드해야 한다 -> : ConfigDefaults
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadConfigDefaults`

🔵 **[G-DAR-360]** Core - LoadStoredConfig
THE SYSTEM SHALL `loadStoredConfig`함수 를 통해 데이터를 로드해야 한다 -> : StoredConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadStoredConfig`

🔵 **[G-DAR-361]** Core - SaveConfig
THE SYSTEM SHALL `saveConfig`함수  (입력: config: : StoredConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `saveConfig`

🔵 **[G-DAR-362]** Core - SaveWorkspaceConversation
THE SYSTEM SHALL `saveWorkspaceConversation`함수  (입력: workspaceId: : string, messages: : StoredMessage[], tokenUsage: : WorkspaceConversation['tokenUsage'])를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `saveWorkspaceConversation`

🔵 **[G-DAR-363]** Core - LoadWorkspaceConversation
THE SYSTEM SHALL `loadWorkspaceConversation`함수  (입력: workspaceId: : string)를 통해 데이터를 로드해야 한다 -> : WorkspaceConversation | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadWorkspaceConversation`

🔵 **[G-DAR-364]** Core - SaveWorkspacePlan
THE SYSTEM SHALL `saveWorkspacePlan`함수  (입력: workspaceId: : string, plan: : Plan)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `saveWorkspacePlan`

🔵 **[G-DAR-365]** Core - LoadWorkspacePlan
THE SYSTEM SHALL `loadWorkspacePlan`함수  (입력: workspaceId: : string)를 통해 데이터를 로드해야 한다 -> : Plan | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadWorkspacePlan`

🔵 **[G-DAR-366]** Core - LoadAppTheme
THE SYSTEM SHALL `loadAppTheme`함수 를 통해 데이터를 로드해야 한다 -> : ThemeOverrides | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadAppTheme`

🔵 **[G-DAR-367]** Core - SaveAppTheme
THE SYSTEM SHALL `saveAppTheme`함수  (입력: theme: : ThemeOverrides)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `saveAppTheme`

🔵 **[G-DAR-368]** Core - LoadPresetThemes
THE SYSTEM SHALL `loadPresetThemes`함수 를 통해 데이터를 로드해야 한다 -> : PresetTheme[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadPresetThemes`

🔵 **[G-DAR-369]** Core - LoadPresetTheme
THE SYSTEM SHALL `loadPresetTheme`함수  (입력: id: : string)를 통해 데이터를 로드해야 한다 -> : PresetTheme | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `loadPresetTheme`

🔵 **[G-DAR-370]** Core - StoredConfig
THE SYSTEM SHALL `StoredConfig` 데이터 구조체를 제공하며, 0 개의 필드로 StoredConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `StoredConfig`

🔵 **[G-DAR-371]** Core - WorkspaceConversation
THE SYSTEM SHALL `WorkspaceConversation` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceConversation 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/storage.ts` - `WorkspaceConversation`

🔵 **[G-DAR-372]** Core - ThemeColors
THE SYSTEM SHALL `ThemeColors` 데이터 구조체를 제공하며, 0 개의 필드로 ThemeColors 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `ThemeColors`

🔵 **[G-DAR-373]** Core - SurfaceColors
THE SYSTEM SHALL `SurfaceColors` 데이터 구조체를 제공하며, 0 개의 필드로 SurfaceColors 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `SurfaceColors`

🔵 **[G-DAR-374]** Core - ThemeOverrides
THE SYSTEM SHALL `ThemeOverrides` 데이터 구조체를 제공하며, 0 개의 필드로 ThemeOverrides 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `ThemeOverrides`

🔵 **[G-DAR-375]** Core - ShikiThemeConfig
THE SYSTEM SHALL `ShikiThemeConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiThemeConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `ShikiThemeConfig`

🔵 **[G-DAR-376]** Core - ThemeFile
THE SYSTEM SHALL `ThemeFile` 데이터 구조체를 제공하며, 0 개의 필드로 ThemeFile 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `ThemeFile`

🔵 **[G-DAR-377]** Core - PresetTheme
THE SYSTEM SHALL `PresetTheme` 데이터 구조체를 제공하며, 0 개의 필드로 PresetTheme 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/theme.ts` - `PresetTheme`

🔵 **[G-DAR-378]** Core - ValidationIssue
THE SYSTEM SHALL `ValidationIssue` 데이터 구조체를 제공하며, 0 개의 필드로 ValidationIssue 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `ValidationIssue`

🔵 **[G-DAR-379]** Core - ValidationResult
THE SYSTEM SHALL `ValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 ValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `ValidationResult`

🔵 **[G-DAR-380]** Core - ConfigFileDetection
THE SYSTEM SHALL `ConfigFileDetection` 데이터 구조체를 제공하며, 0 개의 필드로 ConfigFileDetection 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/validators.ts` - `ConfigFileDetection`

🔵 **[G-DAR-381]** Core - LoadPreferences
THE SYSTEM SHALL `loadPreferences`함수 를 통해 데이터를 로드해야 한다 -> : UserPreferences | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/watcher.ts` - `loadPreferences`

🔵 **[G-DAR-382]** Core - UserPreferences
THE SYSTEM SHALL `UserPreferences` 데이터 구조체를 제공하며, 0 개의 필드로 UserPreferences 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/watcher.ts` - `UserPreferences`

🔵 **[G-DAR-383]** Core - ConfigWatcherCallbacks
THE SYSTEM SHALL `ConfigWatcherCallbacks` 데이터 구조체를 제공하며, 0 개의 필드로 ConfigWatcherCallbacks 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/watcher.ts` - `ConfigWatcherCallbacks`

🔵 **[G-DAR-384]** Core - ConfigWatcher
THE SYSTEM SHALL `ConfigWatcher` 데이터 구조체를 제공하며, 11 개의 필드로 ConfigWatcher 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/config/watcher.ts` - `ConfigWatcher`

🔵 **[G-DAR-385]** Core - EnvironmentBackend
THE SYSTEM SHALL `EnvironmentBackend` 데이터 구조체를 제공하며, 2 개의 필드로 EnvironmentBackend 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/backends/env.ts` - `EnvironmentBackend`

🔵 **[G-DAR-386]** Core - SecureStorageBackend
THE SYSTEM SHALL `SecureStorageBackend` 데이터 구조체를 제공하며, 5 개의 필드로 SecureStorageBackend 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/backends/secure-storage.ts` - `SecureStorageBackend`

🔵 **[G-DAR-387]** Core - CredentialBackend
THE SYSTEM SHALL `CredentialBackend` 데이터 구조체를 제공하며, 0 개의 필드로 CredentialBackend 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/backends/types.ts` - `CredentialBackend`

🔵 **[G-DAR-388]** Core - CredentialManager
THE SYSTEM SHALL `CredentialManager` 데이터 구조체를 제공하며, 4 개의 필드로 CredentialManager 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/manager.ts` - `CredentialManager`

🔵 **[G-DAR-389]** Core - CredentialId
THE SYSTEM SHALL `CredentialId` 데이터 구조체를 제공하며, 0 개의 필드로 CredentialId 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/types.ts` - `CredentialId`

🔵 **[G-DAR-390]** Core - StoredCredential
THE SYSTEM SHALL `StoredCredential` 데이터 구조체를 제공하며, 0 개의 필드로 StoredCredential 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/credentials/types.ts` - `StoredCredential`

🔵 **[G-DAR-391]** Core - DocInfo
THE SYSTEM SHALL `DocInfo` 데이터 구조체를 제공하며, 0 개의 필드로 DocInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/doc-links.ts` - `DocInfo`

🔵 **[G-DAR-392]** Core - SourceGuideFrontmatter
THE SYSTEM SHALL `SourceGuideFrontmatter` 데이터 구조체를 제공하며, 0 개의 필드로 SourceGuideFrontmatter 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/source-guides.ts` - `SourceGuideFrontmatter`

🔵 **[G-DAR-393]** Core - ParsedSourceGuide
THE SYSTEM SHALL `ParsedSourceGuide` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedSourceGuide 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/docs/source-guides.ts` - `ParsedSourceGuide`

🔵 **[G-DAR-394]** Core - HeadlessRunner
THE SYSTEM SHALL `HeadlessRunner` 데이터 구조체를 제공하며, 4 개의 필드로 HeadlessRunner 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/runner.ts` - `HeadlessRunner`

🔵 **[G-DAR-395]** Core - HeadlessConfig
THE SYSTEM SHALL `HeadlessConfig` 데이터 구조체를 제공하며, 0 개의 필드로 HeadlessConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/types.ts` - `HeadlessConfig`

🔵 **[G-DAR-396]** Core - HeadlessResult
THE SYSTEM SHALL `HeadlessResult` 데이터 구조체를 제공하며, 0 개의 필드로 HeadlessResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/types.ts` - `HeadlessResult`

🔵 **[G-DAR-397]** Core - ToolCallRecord
THE SYSTEM SHALL `ToolCallRecord` 데이터 구조체를 제공하며, 0 개의 필드로 ToolCallRecord 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/types.ts` - `ToolCallRecord`

🔵 **[G-DAR-398]** Core - HeadlessError
THE SYSTEM SHALL `HeadlessError` 데이터 구조체를 제공하며, 0 개의 필드로 HeadlessError 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/headless/types.ts` - `HeadlessError`

🔵 **[G-DAR-399]** Core - IconConfig
THE SYSTEM SHALL `IconConfig` 데이터 구조체를 제공하며, 0 개의 필드로 IconConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/icons/types.ts` - `IconConfig`

🔵 **[G-DAR-400]** Core - ResolvedEntityIcon
THE SYSTEM SHALL `ResolvedEntityIcon` 데이터 구조체를 제공하며, 0 개의 필드로 ResolvedEntityIcon 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/icons/types.ts` - `ResolvedEntityIcon`

🔵 **[G-DAR-401]** Core - AutoLabelMatch
THE SYSTEM SHALL `AutoLabelMatch` 데이터 구조체를 제공하며, 0 개의 필드로 AutoLabelMatch 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/auto/types.ts` - `AutoLabelMatch`

🔵 **[G-DAR-402]** Core - AutoLabelValidationResult
THE SYSTEM SHALL `AutoLabelValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 AutoLabelValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/auto/validation.ts` - `AutoLabelValidationResult`

🔵 **[G-DAR-403]** Core - LoadLabelConfig
THE SYSTEM SHALL `loadLabelConfig`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : WorkspaceLabelConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `loadLabelConfig`

🔵 **[G-DAR-404]** Core - SaveLabelConfig
THE SYSTEM SHALL `saveLabelConfig`함수  (입력: workspaceRootPath: : string, config: : WorkspaceLabelConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/storage.ts` - `saveLabelConfig`

🔵 **[G-DAR-405]** Core - LabelTreeNode
THE SYSTEM SHALL `LabelTreeNode` 데이터 구조체를 제공하며, 0 개의 필드로 LabelTreeNode 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/tree.ts` - `LabelTreeNode`

🔵 **[G-DAR-406]** Core - AutoLabelRule
THE SYSTEM SHALL `AutoLabelRule` 데이터 구조체를 제공하며, 0 개의 필드로 AutoLabelRule 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `AutoLabelRule`

🔵 **[G-DAR-407]** Core - LabelConfig
THE SYSTEM SHALL `LabelConfig` 데이터 구조체를 제공하며, 0 개의 필드로 LabelConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `LabelConfig`

🔵 **[G-DAR-408]** Core - WorkspaceLabelConfig
THE SYSTEM SHALL `WorkspaceLabelConfig` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceLabelConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `WorkspaceLabelConfig`

🔵 **[G-DAR-409]** Core - CreateLabelInput
THE SYSTEM SHALL `CreateLabelInput` 데이터 구조체를 제공하며, 0 개의 필드로 CreateLabelInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `CreateLabelInput`

🔵 **[G-DAR-410]** Core - UpdateLabelInput
THE SYSTEM SHALL `UpdateLabelInput` 데이터 구조체를 제공하며, 0 개의 필드로 UpdateLabelInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `UpdateLabelInput`

🔵 **[G-DAR-411]** Core - ParsedLabelEntry
THE SYSTEM SHALL `ParsedLabelEntry` 데이터 구조체를 제공하며, 0 개의 필드로 ParsedLabelEntry 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/labels/types.ts` - `ParsedLabelEntry`

🔵 **[G-DAR-412]** Core - HttpMcpClientConfig
THE SYSTEM SHALL `HttpMcpClientConfig` 데이터 구조체를 제공하며, 0 개의 필드로 HttpMcpClientConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/client.ts` - `HttpMcpClientConfig`

🔵 **[G-DAR-413]** Core - StdioMcpClientConfig
THE SYSTEM SHALL `StdioMcpClientConfig` 데이터 구조체를 제공하며, 0 개의 필드로 StdioMcpClientConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/client.ts` - `StdioMcpClientConfig`

🔵 **[G-DAR-414]** Core - CraftMcpClient
THE SYSTEM SHALL `CraftMcpClient` 데이터 구조체를 제공하며, 3 개의 필드로 CraftMcpClient 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/client.ts` - `CraftMcpClient`

🔵 **[G-DAR-415]** Core - InvalidProperty
THE SYSTEM SHALL `InvalidProperty` 데이터 구조체를 제공하며, 0 개의 필드로 InvalidProperty 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/validation.ts` - `InvalidProperty`

🔵 **[G-DAR-416]** Core - McpValidationResult
THE SYSTEM SHALL `McpValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 McpValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/validation.ts` - `McpValidationResult`

🔵 **[G-DAR-417]** Core - McpValidationConfig
THE SYSTEM SHALL `McpValidationConfig` 데이터 구조체를 제공하며, 0 개의 필드로 McpValidationConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/validation.ts` - `McpValidationConfig`

🔵 **[G-DAR-418]** Core - StdioValidationConfig
THE SYSTEM SHALL `StdioValidationConfig` 데이터 구조체를 제공하며, 0 개의 필드로 StdioValidationConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/mcp/validation.ts` - `StdioValidationConfig`

🔵 **[G-DAR-419]** Core - LastApiError
THE SYSTEM SHALL `LastApiError` 데이터 구조체를 제공하며, 0 개의 필드로 LastApiError 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/network-interceptor.ts` - `LastApiError`

🔵 **[G-DAR-420]** Core - DebugModeConfig
THE SYSTEM SHALL `DebugModeConfig` 데이터 구조체를 제공하며, 0 개의 필드로 DebugModeConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `DebugModeConfig`

🔵 **[G-DAR-421]** Core - SystemPromptOptions
THE SYSTEM SHALL `SystemPromptOptions` 데이터 구조체를 제공하며, 0 개의 필드로 SystemPromptOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/prompts/system.ts` - `SystemPromptOptions`

🔵 **[G-DAR-422]** Core - FuzzyResult
THE SYSTEM SHALL `FuzzyResult` 데이터 구조체를 제공하며, 0 개의 필드로 FuzzyResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/search/fuzzy.ts` - `FuzzyResult`

🔵 **[G-DAR-423]** Core - GetSessionDownloadsPath
THE SYSTEM SHALL `getSessionDownloadsPath`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 값을 조회해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `getSessionDownloadsPath`

🔵 **[G-DAR-424]** Core - SaveSession
THE SYSTEM SHALL `saveSession`함수  (입력: session: : StoredSession)를 통해 데이터를 저장해야 한다 -> : Promise<void>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `saveSession`

🔵 **[G-DAR-425]** Core - LoadSession
THE SYSTEM SHALL `loadSession`함수  (입력: workspaceRootPath: : string, sessionId: : string)를 통해 데이터를 로드해야 한다 -> : StoredSession | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `loadSession`

🔵 **[G-DAR-426]** Core - SavePlanToFile
THE SYSTEM SHALL `savePlanToFile`함수  (입력: workspaceRootPath: : string, sessionId: : string, plan: : Plan, fileName: : string)를 통해 데이터를 저장해야 한다 -> : string
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `savePlanToFile`

🔵 **[G-DAR-427]** Core - LoadPlanFromFile
THE SYSTEM SHALL `loadPlanFromFile`함수  (입력: workspaceRootPath: : string, sessionId: : string, fileName: : string)를 통해 데이터를 로드해야 한다 -> : Plan | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `loadPlanFromFile`

🔵 **[G-DAR-428]** Core - LoadPlanFromPath
THE SYSTEM SHALL `loadPlanFromPath`함수  (입력: filePath: : string)를 통해 데이터를 로드해야 한다 -> : Plan | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/storage.ts` - `loadPlanFromPath`

🔵 **[G-DAR-429]** Core - SessionTokenUsage
THE SYSTEM SHALL `SessionTokenUsage` 데이터 구조체를 제공하며, 0 개의 필드로 SessionTokenUsage 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/types.ts` - `SessionTokenUsage`

🔵 **[G-DAR-430]** Core - SessionConfig
THE SYSTEM SHALL `SessionConfig` 데이터 구조체를 제공하며, 0 개의 필드로 SessionConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/types.ts` - `SessionConfig`

🔵 **[G-DAR-431]** Core - StoredSession
THE SYSTEM SHALL `StoredSession` 데이터 구조체를 제공하며, 0 개의 필드로 StoredSession 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/types.ts` - `StoredSession`

🔵 **[G-DAR-432]** Core - SessionHeader
THE SYSTEM SHALL `SessionHeader` 데이터 구조체를 제공하며, 0 개의 필드로 SessionHeader 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/types.ts` - `SessionHeader`

🔵 **[G-DAR-433]** Core - SessionMetadata
THE SYSTEM SHALL `SessionMetadata` 데이터 구조체를 제공하며, 0 개의 필드로 SessionMetadata 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sessions/types.ts` - `SessionMetadata`

🔵 **[G-DAR-434]** Core - LoadSkill
THE SYSTEM SHALL `loadSkill`함수  (입력: workspaceRoot: : string, slug: : string)를 통해 데이터를 로드해야 한다 -> : LoadedSkill | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `loadSkill`

🔵 **[G-DAR-435]** Core - LoadWorkspaceSkills
THE SYSTEM SHALL `loadWorkspaceSkills`함수  (입력: workspaceRoot: : string)를 통해 데이터를 로드해야 한다 -> : LoadedSkill[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `loadWorkspaceSkills`

🔵 **[G-DAR-436]** Core - DownloadSkillIcon
THE SYSTEM SHALL `downloadSkillIcon`함수  (입력: skillDir: : string, iconUrl: : string)를 통해 downloadSkillIcon 작업을 수행해야 한다 -> : Promise<string | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `downloadSkillIcon`

🔵 **[G-DAR-437]** Core - SkillNeedsIconDownload
THE SYSTEM SHALL `skillNeedsIconDownload`함수  (입력: skill: : LoadedSkill)를 통해 skillNeedsIconDownload 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/storage.ts` - `skillNeedsIconDownload`

🔵 **[G-DAR-438]** Core - SkillMetadata
THE SYSTEM SHALL `SkillMetadata` 데이터 구조체를 제공하며, 0 개의 필드로 SkillMetadata 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/types.ts` - `SkillMetadata`

🔵 **[G-DAR-439]** Core - LoadedSkill
THE SYSTEM SHALL `LoadedSkill` 데이터 구조체를 제공하며, 0 개의 필드로 LoadedSkill 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/skills/types.ts` - `LoadedSkill`

🔵 **[G-DAR-440]** Core - AuthResult
THE SYSTEM SHALL `AuthResult` 데이터 구조체를 제공하며, 0 개의 필드로 AuthResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/credential-manager.ts` - `AuthResult`

🔵 **[G-DAR-441]** Core - BasicAuthCredential
THE SYSTEM SHALL `BasicAuthCredential` 데이터 구조체를 제공하며, 0 개의 필드로 BasicAuthCredential 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/credential-manager.ts` - `BasicAuthCredential`

🔵 **[G-DAR-442]** Core - SourceCredentialManager
THE SYSTEM SHALL `SourceCredentialManager` 데이터 구조체를 제공하며, 1 개의 필드로 SourceCredentialManager 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/credential-manager.ts` - `SourceCredentialManager`

🔵 **[G-DAR-443]** Core - SourceWithCredential
THE SYSTEM SHALL `SourceWithCredential` 데이터 구조체를 제공하며, 0 개의 필드로 SourceWithCredential 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/server-builder.ts` - `SourceWithCredential`

🔵 **[G-DAR-444]** Core - BuiltServers
THE SYSTEM SHALL `BuiltServers` 데이터 구조체를 제공하며, 0 개의 필드로 BuiltServers 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/server-builder.ts` - `BuiltServers`

🔵 **[G-DAR-445]** Core - SourceServerBuilder
THE SYSTEM SHALL `SourceServerBuilder` 데이터 구조체를 제공하며, 0 개의 필드로 SourceServerBuilder 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/server-builder.ts` - `SourceServerBuilder`

🔵 **[G-DAR-446]** Core - LoadSourceConfig
THE SYSTEM SHALL `loadSourceConfig`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 데이터를 로드해야 한다 -> : FolderSourceConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `loadSourceConfig`

🔵 **[G-DAR-447]** Core - SaveSourceConfig
THE SYSTEM SHALL `saveSourceConfig`함수  (입력: workspaceRootPath: : string, config: : FolderSourceConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `saveSourceConfig`

🔵 **[G-DAR-448]** Core - LoadSourceGuide
THE SYSTEM SHALL `loadSourceGuide`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 데이터를 로드해야 한다 -> : SourceGuide | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `loadSourceGuide`

🔵 **[G-DAR-449]** Core - SaveSourceGuide
THE SYSTEM SHALL `saveSourceGuide`함수  (입력: workspaceRootPath: : string, sourceSlug: : string, guide: : SourceGuide)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `saveSourceGuide`

🔵 **[G-DAR-450]** Core - DownloadSourceIcon
THE SYSTEM SHALL `downloadSourceIcon`함수  (입력: workspaceRootPath: : string, sourceSlug: : string, iconUrl: : string)를 통해 downloadSourceIcon 작업을 수행해야 한다 -> : Promise<string | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `downloadSourceIcon`

🔵 **[G-DAR-451]** Core - SourceNeedsIconDownload
THE SYSTEM SHALL `sourceNeedsIconDownload`함수  (입력: workspaceRootPath: : string, sourceSlug: : string, config: : FolderSourceConfig)를 통해 sourceNeedsIconDownload 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `sourceNeedsIconDownload`

🔵 **[G-DAR-452]** Core - LoadSource
THE SYSTEM SHALL `loadSource`함수  (입력: workspaceRootPath: : string, sourceSlug: : string)를 통해 데이터를 로드해야 한다 -> : LoadedSource | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `loadSource`

🔵 **[G-DAR-453]** Core - LoadWorkspaceSources
THE SYSTEM SHALL `loadWorkspaceSources`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : LoadedSource[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `loadWorkspaceSources`

🔵 **[G-DAR-454]** Core - LoadAllSources
THE SYSTEM SHALL `loadAllSources`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : LoadedSource[]
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/storage.ts` - `loadAllSources`

🔵 **[G-DAR-455]** Core - McpSourceConfig
THE SYSTEM SHALL `McpSourceConfig` 데이터 구조체를 제공하며, 0 개의 필드로 McpSourceConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `McpSourceConfig`

🔵 **[G-DAR-456]** Core - ApiTestEndpoint
THE SYSTEM SHALL `ApiTestEndpoint` 데이터 구조체를 제공하며, 0 개의 필드로 ApiTestEndpoint 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `ApiTestEndpoint`

🔵 **[G-DAR-457]** Core - ApiSourceConfig
THE SYSTEM SHALL `ApiSourceConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ApiSourceConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `ApiSourceConfig`

🔵 **[G-DAR-458]** Core - LocalSourceConfig
THE SYSTEM SHALL `LocalSourceConfig` 데이터 구조체를 제공하며, 0 개의 필드로 LocalSourceConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `LocalSourceConfig`

🔵 **[G-DAR-459]** Core - FolderSourceConfig
THE SYSTEM SHALL `FolderSourceConfig` 데이터 구조체를 제공하며, 0 개의 필드로 FolderSourceConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `FolderSourceConfig`

🔵 **[G-DAR-460]** Core - SourceGuide
THE SYSTEM SHALL `SourceGuide` 데이터 구조체를 제공하며, 0 개의 필드로 SourceGuide 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `SourceGuide`

🔵 **[G-DAR-461]** Core - LoadedSource
THE SYSTEM SHALL `LoadedSource` 데이터 구조체를 제공하며, 0 개의 필드로 LoadedSource 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `LoadedSource`

🔵 **[G-DAR-462]** Core - CreateSourceInput
THE SYSTEM SHALL `CreateSourceInput` 데이터 구조체를 제공하며, 0 개의 필드로 CreateSourceInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `CreateSourceInput`

🔵 **[G-DAR-463]** Core - ApiConfig
THE SYSTEM SHALL `ApiConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ApiConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/sources/types.ts` - `ApiConfig`

🔵 **[G-DAR-464]** Core - LoadStatusConfig
THE SYSTEM SHALL `loadStatusConfig`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : WorkspaceStatusConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `loadStatusConfig`

🔵 **[G-DAR-465]** Core - SaveStatusConfig
THE SYSTEM SHALL `saveStatusConfig`함수  (입력: workspaceRootPath: : string, config: : WorkspaceStatusConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `saveStatusConfig`

🔵 **[G-DAR-466]** Core - DownloadStatusIcon
THE SYSTEM SHALL `downloadStatusIcon`함수  (입력: workspaceRootPath: : string, statusId: : string, iconUrl: : string)를 통해 downloadStatusIcon 작업을 수행해야 한다 -> : Promise<string | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `downloadStatusIcon`

🔵 **[G-DAR-467]** Core - StatusNeedsIconDownload
THE SYSTEM SHALL `statusNeedsIconDownload`함수  (입력: workspaceRootPath: : string, status: : StatusConfig)를 통해 statusNeedsIconDownload 작업을 수행해야 한다 -> : boolean
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/storage.ts` - `statusNeedsIconDownload`

🔵 **[G-DAR-468]** Core - StatusConfig
THE SYSTEM SHALL `StatusConfig` 데이터 구조체를 제공하며, 0 개의 필드로 StatusConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/types.ts` - `StatusConfig`

🔵 **[G-DAR-469]** Core - WorkspaceStatusConfig
THE SYSTEM SHALL `WorkspaceStatusConfig` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceStatusConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/types.ts` - `WorkspaceStatusConfig`

🔵 **[G-DAR-470]** Core - CreateStatusInput
THE SYSTEM SHALL `CreateStatusInput` 데이터 구조체를 제공하며, 0 개의 필드로 CreateStatusInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/types.ts` - `CreateStatusInput`

🔵 **[G-DAR-471]** Core - UpdateStatusInput
THE SYSTEM SHALL `UpdateStatusInput` 데이터 구조체를 제공하며, 0 개의 필드로 UpdateStatusInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/statuses/types.ts` - `UpdateStatusInput`

🔵 **[G-DAR-472]** Core - IREGEX
THE SYSTEM SHALL `IREGEX` 데이터 구조체를 제공하며, 0 개의 필드로 IREGEX 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/types/incr-regex-package.d.ts` - `IREGEX`

🔵 **[G-DAR-473]** Core - ToolIconEntry
THE SYSTEM SHALL `ToolIconEntry` 데이터 구조체를 제공하며, 0 개의 필드로 ToolIconEntry 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/cli-icon-resolver.ts` - `ToolIconEntry`

🔵 **[G-DAR-474]** Core - ToolIconConfig
THE SYSTEM SHALL `ToolIconConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ToolIconConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/cli-icon-resolver.ts` - `ToolIconConfig`

🔵 **[G-DAR-475]** Core - ToolIconMatch
THE SYSTEM SHALL `ToolIconMatch` 데이터 구조체를 제공하며, 0 개의 필드로 ToolIconMatch 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/cli-icon-resolver.ts` - `ToolIconMatch`

🔵 **[G-DAR-476]** Core - FileAttachment
THE SYSTEM SHALL `FileAttachment` 데이터 구조체를 제공하며, 0 개의 필드로 FileAttachment 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/files.ts` - `FileAttachment`

🔵 **[G-DAR-477]** Core - ImageValidationResult
THE SYSTEM SHALL `ImageValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 ImageValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/files.ts` - `ImageValidationResult`

🔵 **[G-DAR-478]** Core - ResolvedIcon
THE SYSTEM SHALL `ResolvedIcon` 데이터 구조체를 제공하며, 0 개의 필드로 ResolvedIcon 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/icon.ts` - `ResolvedIcon`

🔵 **[G-DAR-479]** Core - MaskOptions
THE SYSTEM SHALL `MaskOptions` 데이터 구조체를 제공하며, 0 개의 필드로 MaskOptions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/mask.ts` - `MaskOptions`

🔵 **[G-DAR-480]** Core - PerfSpan
THE SYSTEM SHALL `PerfSpan` 데이터 구조체를 제공하며, 0 개의 필드로 PerfSpan 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/perf.ts` - `PerfSpan`

🔵 **[G-DAR-481]** Core - SummarizationContext
THE SYSTEM SHALL `SummarizationContext` 데이터 구조체를 제공하며, 0 개의 필드로 SummarizationContext 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/utils/summarize.ts` - `SummarizationContext`

🔵 **[G-DAR-482]** Core - UrlValidationResult
THE SYSTEM SHALL `UrlValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 UrlValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/validation/url-validator.ts` - `UrlValidationResult`

🔵 **[G-DAR-483]** Core - DownloadArchive
THE SYSTEM SHALL `downloadArchive`함수  (입력: params: : { url: string, sha256: string })를 통해 downloadArchive 작업을 수행해야 한다 -> : Promise<ArrayBuffer | null>
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/install.ts` - `downloadArchive`

🔵 **[G-DAR-484]** Core - BinaryInfo
THE SYSTEM SHALL `BinaryInfo` 데이터 구조체를 제공하며, 0 개의 필드로 BinaryInfo 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/manifest.ts` - `BinaryInfo`

🔵 **[G-DAR-485]** Core - VersionManifest
THE SYSTEM SHALL `VersionManifest` 데이터 구조체를 제공하며, 0 개의 필드로 VersionManifest 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/version/manifest.ts` - `VersionManifest`

🔵 **[G-DAR-486]** Core - LoadViewsConfig
THE SYSTEM SHALL `loadViewsConfig`함수  (입력: workspaceRootPath: : string)를 통해 데이터를 로드해야 한다 -> : ViewsConfig
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/storage.ts` - `loadViewsConfig`

🔵 **[G-DAR-487]** Core - SaveViewsConfig
THE SYSTEM SHALL `saveViewsConfig`함수  (입력: workspaceRootPath: : string, config: : ViewsConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/storage.ts` - `saveViewsConfig`

🔵 **[G-DAR-488]** Core - SaveViews
THE SYSTEM SHALL `saveViews`함수  (입력: workspaceRootPath: : string, views: : ViewConfig[])를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/storage.ts` - `saveViews`

🔵 **[G-DAR-489]** Core - ViewsConfig
THE SYSTEM SHALL `ViewsConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ViewsConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/storage.ts` - `ViewsConfig`

🔵 **[G-DAR-490]** Core - ViewConfig
THE SYSTEM SHALL `ViewConfig` 데이터 구조체를 제공하며, 0 개의 필드로 ViewConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/types.ts` - `ViewConfig`

🔵 **[G-DAR-491]** Core - CompiledView
THE SYSTEM SHALL `CompiledView` 데이터 구조체를 제공하며, 0 개의 필드로 CompiledView 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/types.ts` - `CompiledView`

🔵 **[G-DAR-492]** Core - ViewEvaluationContext
THE SYSTEM SHALL `ViewEvaluationContext` 데이터 구조체를 제공하며, 0 개의 필드로 ViewEvaluationContext 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/types.ts` - `ViewEvaluationContext`

🔵 **[G-DAR-493]** Core - ValidationResult
THE SYSTEM SHALL `ValidationResult` 데이터 구조체를 제공하며, 0 개의 필드로 ValidationResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/views/validation.ts` - `ValidationResult`

🔵 **[G-DAR-494]** Core - LoadWorkspaceConfig
THE SYSTEM SHALL `loadWorkspaceConfig`함수  (입력: rootPath: : string)를 통해 데이터를 로드해야 한다 -> : WorkspaceConfig | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `loadWorkspaceConfig`

🔵 **[G-DAR-495]** Core - SaveWorkspaceConfig
THE SYSTEM SHALL `saveWorkspaceConfig`함수  (입력: rootPath: : string, config: : WorkspaceConfig)를 통해 데이터를 저장해야 한다 -> : void
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `saveWorkspaceConfig`

🔵 **[G-DAR-496]** Core - LoadWorkspace
THE SYSTEM SHALL `loadWorkspace`함수  (입력: rootPath: : string)를 통해 데이터를 로드해야 한다 -> : LoadedWorkspace | null
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/storage.ts` - `loadWorkspace`

🔵 **[G-DAR-497]** Core - LocalMcpConfig
THE SYSTEM SHALL `LocalMcpConfig` 데이터 구조체를 제공하며, 0 개의 필드로 LocalMcpConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/types.ts` - `LocalMcpConfig`

🔵 **[G-DAR-498]** Core - WorkspaceConfig
THE SYSTEM SHALL `WorkspaceConfig` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceConfig 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/types.ts` - `WorkspaceConfig`

🔵 **[G-DAR-499]** Core - CreateWorkspaceInput
THE SYSTEM SHALL `CreateWorkspaceInput` 데이터 구조체를 제공하며, 0 개의 필드로 CreateWorkspaceInput 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/types.ts` - `CreateWorkspaceInput`

🔵 **[G-DAR-500]** Core - LoadedWorkspace
THE SYSTEM SHALL `LoadedWorkspace` 데이터 구조체를 제공하며, 0 개의 필드로 LoadedWorkspace 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/types.ts` - `LoadedWorkspace`

🔵 **[G-DAR-501]** Core - WorkspaceSummary
THE SYSTEM SHALL `WorkspaceSummary` 데이터 구조체를 제공하며, 0 개의 필드로 WorkspaceSummary 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/shared/src/workspaces/types.ts` - `WorkspaceSummary`

🔵 **[G-DAR-502]** Core - FileTypeIconProps
THE SYSTEM SHALL `FileTypeIconProps` 데이터 구조체를 제공하며, 0 개의 필드로 FileTypeIconProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/attachment-helpers.tsx` - `FileTypeIconProps`

🔵 **[G-DAR-503]** Core - InlineActivityItem
THE SYSTEM SHALL `InlineActivityItem` 데이터 구조체를 제공하며, 0 개의 필드로 InlineActivityItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/InlineExecution.tsx` - `InlineActivityItem`

🔵 **[G-DAR-504]** Core - InlineExecutionProps
THE SYSTEM SHALL `InlineExecutionProps` 데이터 구조체를 제공하며, 0 개의 필드로 InlineExecutionProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/InlineExecution.tsx` - `InlineExecutionProps`

🔵 **[G-DAR-505]** Core - SessionViewerProps
THE SYSTEM SHALL `SessionViewerProps` 데이터 구조체를 제공하며, 0 개의 필드로 SessionViewerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/SessionViewer.tsx` - `SessionViewerProps`

🔵 **[G-DAR-506]** Core - SystemMessageProps
THE SYSTEM SHALL `SystemMessageProps` 데이터 구조체를 제공하며, 0 개의 필드로 SystemMessageProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/SystemMessage.tsx` - `SystemMessageProps`

🔵 **[G-DAR-507]** Core - StoredToMessage
THE SYSTEM SHALL `storedToMessage`함수  (입력: stored: : StoredMessage)를 통해 storedToMessage 작업을 수행해야 한다 -> : Message
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `storedToMessage`

🔵 **[G-DAR-508]** Core - AssistantTurn
THE SYSTEM SHALL `AssistantTurn` 데이터 구조체를 제공하며, 0 개의 필드로 AssistantTurn 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `AssistantTurn`

🔵 **[G-DAR-509]** Core - UserTurn
THE SYSTEM SHALL `UserTurn` 데이터 구조체를 제공하며, 0 개의 필드로 UserTurn 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `UserTurn`

🔵 **[G-DAR-510]** Core - SystemTurn
THE SYSTEM SHALL `SystemTurn` 데이터 구조체를 제공하며, 0 개의 필드로 SystemTurn 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `SystemTurn`

🔵 **[G-DAR-511]** Core - AuthRequestTurn
THE SYSTEM SHALL `AuthRequestTurn` 데이터 구조체를 제공하며, 0 개의 필드로 AuthRequestTurn 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `AuthRequestTurn`

🔵 **[G-DAR-512]** Core - TaskOutputData
THE SYSTEM SHALL `TaskOutputData` 데이터 구조체를 제공하며, 0 개의 필드로 TaskOutputData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `TaskOutputData`

🔵 **[G-DAR-513]** Core - ActivityGroup
THE SYSTEM SHALL `ActivityGroup` 데이터 구조체를 제공하며, 0 개의 필드로 ActivityGroup 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/turn-utils.ts` - `ActivityGroup`

🔵 **[G-DAR-514]** Core - TodoItem
THE SYSTEM SHALL `TodoItem` 데이터 구조체를 제공하며, 0 개의 필드로 TodoItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/TurnCard.tsx` - `TodoItem`

🔵 **[G-DAR-515]** Core - ActivityItem
THE SYSTEM SHALL `ActivityItem` 데이터 구조체를 제공하며, 0 개의 필드로 ActivityItem 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/TurnCard.tsx` - `ActivityItem`

🔵 **[G-DAR-516]** Core - ResponseContent
THE SYSTEM SHALL `ResponseContent` 데이터 구조체를 제공하며, 0 개의 필드로 ResponseContent 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/TurnCard.tsx` - `ResponseContent`

🔵 **[G-DAR-517]** Core - TurnCardProps
THE SYSTEM SHALL `TurnCardProps` 데이터 구조체를 제공하며, 0 개의 필드로 TurnCardProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/TurnCard.tsx` - `TurnCardProps`

🔵 **[G-DAR-518]** Core - TurnCardActionsMenuProps
THE SYSTEM SHALL `TurnCardActionsMenuProps` 데이터 구조체를 제공하며, 0 개의 필드로 TurnCardActionsMenuProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/chat/TurnCardActionsMenu.tsx` - `TurnCardActionsMenuProps`

🔵 **[G-DAR-519]** Core - DiffViewerControlsProps
THE SYSTEM SHALL `DiffViewerControlsProps` 데이터 구조체를 제공하며, 0 개의 필드로 DiffViewerControlsProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/code-viewer/DiffViewerControls.tsx` - `DiffViewerControlsProps`

🔵 **[G-DAR-520]** Core - ShikiCodeViewerProps
THE SYSTEM SHALL `ShikiCodeViewerProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiCodeViewerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/code-viewer/ShikiCodeViewer.tsx` - `ShikiCodeViewerProps`

🔵 **[G-DAR-521]** Core - ShikiDiffViewerProps
THE SYSTEM SHALL `ShikiDiffViewerProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiDiffViewerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/code-viewer/ShikiDiffViewer.tsx` - `ShikiDiffViewerProps`

🔵 **[G-DAR-522]** Core - IconProps
THE SYSTEM SHALL `IconProps` 데이터 구조체를 제공하며, 0 개의 필드로 IconProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/icons/types.ts` - `IconProps`

🔵 **[G-DAR-523]** Core - CodeBlockProps
THE SYSTEM SHALL `CodeBlockProps` 데이터 구조체를 제공하며, 0 개의 필드로 CodeBlockProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/CodeBlock.tsx` - `CodeBlockProps`

🔵 **[G-DAR-524]** Core - MarkdownProps
THE SYSTEM SHALL `MarkdownProps` 데이터 구조체를 제공하며, 0 개의 필드로 MarkdownProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/Markdown.tsx` - `MarkdownProps`

🔵 **[G-DAR-525]** Core - MarkdownDiffBlockProps
THE SYSTEM SHALL `MarkdownDiffBlockProps` 데이터 구조체를 제공하며, 0 개의 필드로 MarkdownDiffBlockProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/MarkdownDiffBlock.tsx` - `MarkdownDiffBlockProps`

🔵 **[G-DAR-526]** Core - MarkdownJsonBlockProps
THE SYSTEM SHALL `MarkdownJsonBlockProps` 데이터 구조체를 제공하며, 0 개의 필드로 MarkdownJsonBlockProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/markdown/MarkdownJsonBlock.tsx` - `MarkdownJsonBlockProps`

🔵 **[G-DAR-527]** Core - CodePreviewOverlayProps
THE SYSTEM SHALL `CodePreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 CodePreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/CodePreviewOverlay.tsx` - `CodePreviewOverlayProps`

🔵 **[G-DAR-528]** Core - ContentFrameProps
THE SYSTEM SHALL `ContentFrameProps` 데이터 구조체를 제공하며, 0 개의 필드로 ContentFrameProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/ContentFrame.tsx` - `ContentFrameProps`

🔵 **[G-DAR-529]** Core - CopyButtonProps
THE SYSTEM SHALL `CopyButtonProps` 데이터 구조체를 제공하며, 0 개의 필드로 CopyButtonProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/CopyButton.tsx` - `CopyButtonProps`

🔵 **[G-DAR-530]** Core - DataTableOverlayProps
THE SYSTEM SHALL `DataTableOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 DataTableOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/DataTableOverlay.tsx` - `DataTableOverlayProps`

🔵 **[G-DAR-531]** Core - DocumentFormattedMarkdownOverlayProps
THE SYSTEM SHALL `DocumentFormattedMarkdownOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 DocumentFormattedMarkdownOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/DocumentFormattedMarkdownOverlay.tsx` - `DocumentFormattedMarkdownOverlayProps`

🔵 **[G-DAR-532]** Core - FullscreenOverlayBaseProps
THE SYSTEM SHALL `FullscreenOverlayBaseProps` 데이터 구조체를 제공하며, 0 개의 필드로 FullscreenOverlayBaseProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/FullscreenOverlayBase.tsx` - `FullscreenOverlayBaseProps`

🔵 **[G-DAR-533]** Core - OverlayTypeBadge
THE SYSTEM SHALL `OverlayTypeBadge` 데이터 구조체를 제공하며, 0 개의 필드로 OverlayTypeBadge 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/FullscreenOverlayBaseHeader.tsx` - `OverlayTypeBadge`

🔵 **[G-DAR-534]** Core - FullscreenOverlayBaseHeaderProps
THE SYSTEM SHALL `FullscreenOverlayBaseHeaderProps` 데이터 구조체를 제공하며, 0 개의 필드로 FullscreenOverlayBaseHeaderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/FullscreenOverlayBaseHeader.tsx` - `FullscreenOverlayBaseHeaderProps`

🔵 **[G-DAR-535]** Core - GenericOverlayProps
THE SYSTEM SHALL `GenericOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 GenericOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/GenericOverlay.tsx` - `GenericOverlayProps`

🔵 **[G-DAR-536]** Core - ImagePreviewOverlayProps
THE SYSTEM SHALL `ImagePreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 ImagePreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/ImagePreviewOverlay.tsx` - `ImagePreviewOverlayProps`

🔵 **[G-DAR-537]** Core - JSONPreviewOverlayProps
THE SYSTEM SHALL `JSONPreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 JSONPreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/JSONPreviewOverlay.tsx` - `JSONPreviewOverlayProps`

🔵 **[G-DAR-538]** Core - FileChange
THE SYSTEM SHALL `FileChange` 데이터 구조체를 제공하며, 0 개의 필드로 FileChange 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/MultiDiffPreviewOverlay.tsx` - `FileChange`

🔵 **[G-DAR-539]** Core - DiffViewerSettings
THE SYSTEM SHALL `DiffViewerSettings` 데이터 구조체를 제공하며, 0 개의 필드로 DiffViewerSettings 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/MultiDiffPreviewOverlay.tsx` - `DiffViewerSettings`

🔵 **[G-DAR-540]** Core - MultiDiffPreviewOverlayProps
THE SYSTEM SHALL `MultiDiffPreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 MultiDiffPreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/MultiDiffPreviewOverlay.tsx` - `MultiDiffPreviewOverlayProps`

🔵 **[G-DAR-541]** Core - OverlayErrorBannerProps
THE SYSTEM SHALL `OverlayErrorBannerProps` 데이터 구조체를 제공하며, 0 개의 필드로 OverlayErrorBannerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/OverlayErrorBanner.tsx` - `OverlayErrorBannerProps`

🔵 **[G-DAR-542]** Core - PDFPreviewOverlayProps
THE SYSTEM SHALL `PDFPreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 PDFPreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/PDFPreviewOverlay.tsx` - `PDFPreviewOverlayProps`

🔵 **[G-DAR-543]** Core - PreviewOverlayProps
THE SYSTEM SHALL `PreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 PreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/PreviewOverlay.tsx` - `PreviewOverlayProps`

🔵 **[G-DAR-544]** Core - TerminalPreviewOverlayProps
THE SYSTEM SHALL `TerminalPreviewOverlayProps` 데이터 구조체를 제공하며, 0 개의 필드로 TerminalPreviewOverlayProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/overlay/TerminalPreviewOverlay.tsx` - `TerminalPreviewOverlayProps`

🔵 **[G-DAR-545]** Core - AnsiSpan
THE SYSTEM SHALL `AnsiSpan` 데이터 구조체를 제공하며, 0 개의 필드로 AnsiSpan 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/terminal/ansi-parser.ts` - `AnsiSpan`

🔵 **[G-DAR-546]** Core - GrepLine
THE SYSTEM SHALL `GrepLine` 데이터 구조체를 제공하며, 0 개의 필드로 GrepLine 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/terminal/ansi-parser.ts` - `GrepLine`

🔵 **[G-DAR-547]** Core - TerminalOutputProps
THE SYSTEM SHALL `TerminalOutputProps` 데이터 구조체를 제공하며, 0 개의 필드로 TerminalOutputProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/terminal/TerminalOutput.tsx` - `TerminalOutputProps`

🔵 **[G-DAR-548]** Core - SpinnerProps
THE SYSTEM SHALL `SpinnerProps` 데이터 구조체를 제공하며, 0 개의 필드로 SpinnerProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/ui/LoadingIndicator.tsx` - `SpinnerProps`

🔵 **[G-DAR-549]** Core - LoadingIndicatorProps
THE SYSTEM SHALL `LoadingIndicatorProps` 데이터 구조체를 제공하며, 0 개의 필드로 LoadingIndicatorProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/ui/LoadingIndicator.tsx` - `LoadingIndicatorProps`

🔵 **[G-DAR-550]** Core - PreviewHeaderBadgeProps
THE SYSTEM SHALL `PreviewHeaderBadgeProps` 데이터 구조체를 제공하며, 0 개의 필드로 PreviewHeaderBadgeProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/ui/PreviewHeader.tsx` - `PreviewHeaderBadgeProps`

🔵 **[G-DAR-551]** Core - SimpleDropdownItemProps
THE SYSTEM SHALL `SimpleDropdownItemProps` 데이터 구조체를 제공하며, 0 개의 필드로 SimpleDropdownItemProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/components/ui/SimpleDropdown.tsx` - `SimpleDropdownItemProps`

🔵 **[G-DAR-552]** Core - PlatformActions
THE SYSTEM SHALL `PlatformActions` 데이터 구조체를 제공하며, 0 개의 필드로 PlatformActions 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/context/PlatformContext.tsx` - `PlatformActions`

🔵 **[G-DAR-553]** Core - PlatformProviderProps
THE SYSTEM SHALL `PlatformProviderProps` 데이터 구조체를 제공하며, 0 개의 필드로 PlatformProviderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/context/PlatformContext.tsx` - `PlatformProviderProps`

🔵 **[G-DAR-554]** Core - ShikiThemeProviderProps
THE SYSTEM SHALL `ShikiThemeProviderProps` 데이터 구조체를 제공하며, 0 개의 필드로 ShikiThemeProviderProps 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/context/ShikiThemeContext.tsx` - `ShikiThemeProviderProps`

🔵 **[G-DAR-555]** Core - FileClassification
THE SYSTEM SHALL `FileClassification` 데이터 구조체를 제공하며, 0 개의 필드로 FileClassification 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/file-classification.ts` - `FileClassification`

🔵 **[G-DAR-556]** Core - ReadResult
THE SYSTEM SHALL `ReadResult` 데이터 구조체를 제공하며, 0 개의 필드로 ReadResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `ReadResult`

🔵 **[G-DAR-557]** Core - BashResult
THE SYSTEM SHALL `BashResult` 데이터 구조체를 제공하며, 0 개의 필드로 BashResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `BashResult`

🔵 **[G-DAR-558]** Core - GrepResult
THE SYSTEM SHALL `GrepResult` 데이터 구조체를 제공하며, 0 개의 필드로 GrepResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `GrepResult`

🔵 **[G-DAR-559]** Core - GlobResult
THE SYSTEM SHALL `GlobResult` 데이터 구조체를 제공하며, 0 개의 필드로 GlobResult 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `GlobResult`

🔵 **[G-DAR-560]** Core - CodeOverlayData
THE SYSTEM SHALL `CodeOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 CodeOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `CodeOverlayData`

🔵 **[G-DAR-561]** Core - TerminalOverlayData
THE SYSTEM SHALL `TerminalOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 TerminalOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `TerminalOverlayData`

🔵 **[G-DAR-562]** Core - GenericOverlayData
THE SYSTEM SHALL `GenericOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 GenericOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `GenericOverlayData`

🔵 **[G-DAR-563]** Core - JSONOverlayData
THE SYSTEM SHALL `JSONOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 JSONOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `JSONOverlayData`

🔵 **[G-DAR-564]** Core - DocumentOverlayData
THE SYSTEM SHALL `DocumentOverlayData` 데이터 구조체를 제공하며, 0 개의 필드로 DocumentOverlayData 데이터를 관리해야 한다
- **Source**: `/mnt/d/DEV/KLIC-SpecDriven/backup/.craft-agents-oss/packages/ui/src/lib/tool-parsers.ts` - `DocumentOverlayData`

---

## 요약

| 항목 | 값 |
|------|----|
| 전체 요구사항 | 1032 |
| ✅ MVP | 0 |
| 🔵 Core | 1032 |
| 🟡 Product | 0 |
| 분석 파일 수 | 590 |
| 전체 신뢰도 | 63.6% |

---

## RFC 2119 키워드 참조

| 키워드 | 의미 |
|--------|------|
| MUST | 절대적 요구사항 |
| SHALL | 필수 행동 |
| SHOULD | 권장 사항 |
| MAY | 선택 사항 |
| MUST NOT | 금지 사항 |

---

## 변경 이력

| 버전 | 날짜 | 작성자 | 변경 내용 |
|------|------|--------|----------|
| 1.0.0 | 2026-02-03 | GIDO Reverse | 역공학 자동 생성 |
