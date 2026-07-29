# Forge Software Design Specification

**Product:** Forge  
**Tagline:** “Into the Forge”  
**Document type:** Software Design Specification (SDS)  
**Status:** Implementation-ready baseline  
**Target platform:** Windows desktop first  
**Proposed product version:** MVP through post-1.0 architecture  
**Last revised:** 2026-07-29

---

## Document Control

### Purpose

This document defines the product behavior, user experience, information architecture, data model, application architecture, quality requirements, and delivery boundaries for Forge. It is the authoritative implementation contract for the MVP and the architectural baseline for later cloud, collaboration, and AI capabilities.

An implementation may change internal mechanics when necessary, but it must preserve the user-visible rules, data semantics, accessibility requirements, and architectural boundaries defined here. Any departure must be recorded as an Architecture Decision Record (ADR) before implementation.

### Product statement

Forge is an offline-first, desktop-first habit tracker for people who want powerful behavior tracking without increasing their dependence on a phone. It combines extremely fast daily interaction with deep, explainable analytics and desktop-native assistance.

### Normative language

- **Must** and **shall** indicate required behavior.
- **Should** indicates a strong recommendation that may be changed only with an explicit documented reason.
- **May** indicates an optional behavior.
- “MVP,” “1.0,” and “post-1.0” indicate delivery scope, not architectural importance.

### Key definitions

| Term | Definition |
|---|---|
| Habit | A desired action. A scheduled occurrence succeeds when the user completes it. |
| Anti-habit | An action the user wants to avoid. A scheduled occurrence succeeds only when the user explicitly confirms that the action did not occur. |
| Occurrence | One scheduled obligation within a defined period, such as a day, week, or month. |
| Progress entry | User-entered progress, an explicit success/failure, or an excusal attached to an occurrence. |
| Due window | The local-time interval in which an occurrence may be completed. |
| Adherence | Completed required units divided by eligible required units, bounded from 0% to 100%. |
| Consistency | Long-term schedule adherence over a selected interval; it is not the same as streak length. |
| Perfect period | A day, week, or month in which every eligible obligation due in that period was completed. |
| Effective date | The date for which data is true. |
| Recorded time | The time at which Forge received or changed that data. |
| Historical mode | A read-only dashboard state calculated using an earlier effective date. |
| Explainability evidence | The source values, sample size, formula, and time range supporting an insight or prediction. |

---

# 1. Product Vision

Forge will be the most capable habit tracker designed specifically for desktop use. It will give users the speed of a keyboard-driven productivity tool, the visual satisfaction of a contribution heatmap, and the analytical depth normally associated with specialist data software.

Forge is not a mobile interface enlarged to fill a monitor. The desktop is treated as an advantage:

- More information can be visible without sacrificing hierarchy.
- Keyboard-first workflows can reduce logging to seconds.
- Reports can compare multiple charts and time periods side by side.
- Windows integrations can provide contextual reminders while the user works.
- Long-lived local storage enables deep history without requiring an account.
- Historical exploration can update the entire workspace, not only one chart.

The intended emotional loop is:

1. **Act:** log progress with minimal friction.
2. **See:** receive immediate, restrained visual feedback.
3. **Understand:** discover explainable patterns in reports.
4. **Anticipate:** see realistic milestones and risks.
5. **Take pride:** unlock visual personalization through sustained effort.

Forge must motivate through growth, curiosity, pride, excitement, and healthy perfectionism. It must never use shame, fear, punitive red states, manipulative urgency, or loss aversion.

### Success outcomes

- A returning user can log all current habits in under 30 seconds.
- A user can answer “How am I doing, why, and what is likely next?” without exporting data.
- Every generated claim can be inspected and traced to source statistics.
- All core tracking, history, analytics, rewards, and customization work offline.
- The architecture can add accounts, synchronization, managers, sharing, and AI without replacing the local domain model.

### Product metrics

Forge should measure success using privacy-respecting, opt-in telemetry only:

- Median time from launch to first log.
- Median number of interactions per logged occurrence.
- Weekly and monthly active retention.
- Percentage of weekly reports opened.
- Percentage of insights expanded to view evidence.
- Percentage of users who customize dashboards or themes.
- Crash-free sessions and successful database migrations.
- Sync correctness and conflict rate after cloud launch.

Engagement time is not a primary success metric. Forge should help users finish quickly when they only need to log progress.

---

# 2. Core Principles

1. **Desktop first.** Design for pointer, keyboard, wide layouts, native windows, and long-running sessions.
2. **Offline is the normal state.** The local database is authoritative for immediate interaction. Network availability must not gate core behavior.
3. **Evidence before interpretation.** Insights, DNA statements, and predictions must expose their evidence and must disappear when evidence is insufficient.
4. **No inferred anti-habit success.** Silence is unknown, never abstinence.
5. **Fast path first, depth on demand.** Daily logging is direct; advanced detail remains one interaction away.
6. **Encouragement without guilt.** Misses are represented neutrally and constructively.
7. **User ownership.** Users can edit and export their history indefinitely unless they have explicitly granted a manager locking authority.
8. **Deterministic domain rules.** Completion, streak, milestone, level, and analytics calculations must be reproducible.
9. **Explainable automation.** Automated recommendations state what changed, over which period, and why the statement is being shown.
10. **Progressive complexity.** Basic users can track one habit without learning analytics terminology; advanced users can inspect formulas and confidence.
11. **Accessible polish.** Premium motion and color never replace labels, focus, contrast, or reduced-motion support.
12. **Stable boundaries.** UI, domain policy, persistence, analytics, platform integration, and future synchronization remain separate modules.

---

# 3. Product Philosophy

### 3.1 The forge metaphor

The product metaphor is refinement through repetition. It should appear in language and restrained visual details, not in ornamental medieval imagery. Preferred terms include “Forge Level,” “milestone,” “crafted,” and “Into the Forge.” Avoid combat, punishment, streak-loss warnings, and failure language that implies moral judgment.

### 3.2 Healthy perfectionism

Forge celebrates complete periods but does not make imperfect periods feel worthless:

- A 92% week remains a strong week.
- A broken streak becomes a completed chapter and a chance to begin another.
- “Unlogged” is distinguished from “failed.”
- Excused or inapplicable occurrences do not silently improve statistics.
- Reports prioritize trend and recovery, not only uninterrupted streaks.

### 3.3 Information density

Desktop information density is valuable when hierarchy is strong. The default dashboard shows several summaries, but each card has one primary message. Dense tables and comparisons belong in analytics views. Users can select Compact, Comfortable, or Spacious density.

### 3.4 Product voice

Forge is calm, direct, specific, and optimistic.

Preferred: “Reading averaged 40 pages/day, up from 35 last week.”  
Avoid: “Amazing! You crushed it!”  
Preferred: “Three entries remain unlogged this week.”  
Avoid: “You failed three habits.”

### 3.5 Ethical behavior

- No dark patterns.
- No paid bypass for achievement rewards.
- No public comparison by default.
- No selling or advertising based on behavioral data.
- No automated health diagnosis.
- Predictions are estimates, not promises.
- AI features must remain optional and cannot be required for core insights.

---

# 4. User Personas

Forge targets broad use, so personas describe modes of use rather than demographic limits.

### 4.1 The Focused Minimalist

- Avoids unnecessary phone use.
- Tracks 3–6 daily habits.
- Wants a rapid keyboard workflow and an uncluttered dashboard.
- Values offline operation and privacy.
- Needs sensible defaults and little configuration.

**Primary journey:** launch with a shortcut, log today, glance at the heatmap, close.

### 4.2 The Data-Curious Improver

- Tracks health, learning, work, and personal habits.
- Wants trends, category comparisons, correlations, and forecasts.
- Enjoys investigating why good and difficult weeks differ.
- Needs confidence indicators and raw source values.

**Primary journey:** review the weekly report, inspect a correlation, adjust a schedule or reminder.

### 4.3 The Desktop Professional

- Spends long periods coding, writing, designing, or studying.
- Wants optional focus detection, stretch, hydration, and eye-rest reminders.
- Often works with multiple monitors and keyboard shortcuts.
- Needs quiet notifications and work-hour controls.

**Primary journey:** Forge runs in the tray, observes opt-in focus state, provides respectful reminders, and opens a compact quick-log window.

### 4.4 The Accountability Seeker

- Wants to share selected habits with a coach, clinician, mentor, or trusted partner.
- Wants clear permission boundaries.
- May consent to locked history to strengthen accountability.
- Needs immediate visibility into who can see and lock what.

**Primary journey:** share a limited habit set, grant a separate lock permission, review the access audit.

### 4.5 The Long-Term Collector

- Maintains years of history.
- Values streaks, lifetime milestones, rare themes, and historical exploration.
- Needs reliable migrations, backups, exports, and fast multi-year heatmaps.

**Primary journey:** move the timeline to a prior year, compare Forge DNA, and revisit earned milestones.

### 4.6 Accessibility contexts

Forge must also serve users who:

- Navigate entirely by keyboard.
- Use Windows screen readers or high-contrast mode.
- Have color-vision differences.
- Experience motion sensitivity.
- Need large text or increased spacing.
- Have attention or cognitive load constraints.

These are not separate personas; accessibility is a requirement across every journey.

---

# 5. Functional Requirements

Requirement identifiers are stable and should be referenced by implementation tasks and tests.

## 5.1 Habit and anti-habit management

- **FR-HAB-001:** Users shall create, view, edit, archive, restore, and delete habits.
- **FR-HAB-002:** Habit type shall be `habit` or `anti-habit`; changing type after progress exists shall require confirmation and shall create a new calculation revision.
- **FR-HAB-003:** Tracking mode shall be binary or measurable.
- **FR-HAB-004:** Each habit shall support name, description, notes, icon, color, category, schedule, target, unit, start date, optional end date, display order, and archived state.
- **FR-HAB-005:** Schedule types shall be daily, weekly, monthly, X times per week, or selected weekdays.
- **FR-HAB-006:** A measurable habit shall support decimal targets and units; values must use fixed-precision decimal storage rather than floating-point storage.
- **FR-HAB-007:** A habit may have one parent and multiple children. Cycles and nesting deeper than three levels shall be rejected.
- **FR-HAB-008:** A parent with active children shall derive its completion from children and shall not accept independent completion progress.
- **FR-HAB-009:** The derived parent succeeds only when all eligible child occurrences in the parent’s matching due window succeed.
- **FR-HAB-010:** Archiving preserves history and removes future obligations.
- **FR-HAB-011:** Permanent deletion shall be available only after an explicit destructive confirmation; records with shared or audit history shall be tombstoned, not physically removed.

## 5.2 Progress logging

- **FR-LOG-001:** Users shall log progress from the dashboard, habit detail, quick-log window, calendar/history editor, and global command palette.
- **FR-LOG-002:** Binary habits shall support complete, explicitly incomplete, unlogged, and excused states.
- **FR-LOG-003:** Binary anti-habits shall support explicit success (“Did not occur”), explicit occurrence (“Occurred”), unlogged, and excused states.
- **FR-LOG-004:** Measurable habits shall support additive entries and direct total correction.
- **FR-LOG-005:** A measurable occurrence succeeds when its valid total meets or exceeds its target.
- **FR-LOG-006:** Progress above target shall be retained for totals and measurable milestones while adherence for that occurrence remains capped at 100%.
- **FR-LOG-007:** Every manual change shall record effective date, recorded time, source, device, and revision.
- **FR-LOG-008:** Undo shall be available for the current session; prior history shall be editable through the history editor.
- **FR-LOG-009:** Notes may be attached to an occurrence without changing progress.
- **FR-LOG-010:** Editing a past entry shall invalidate affected aggregates, insights, DNA, predictions, milestones, and level calculations from that effective date forward.
- **FR-LOG-011:** A manager lock shall prevent mutation only within its authorized scope and date range.

## 5.3 Categories

- **FR-CAT-001:** Users shall create, edit, reorder, archive, restore, and delete categories.
- **FR-CAT-002:** Each category shall support a name, icon, color, description, and display order.
- **FR-CAT-003:** Deleting a category shall require reassignment of its habits or placement into “Uncategorized.”
- **FR-CAT-004:** Category analytics shall aggregate only habits eligible during the selected interval and shall avoid double-counting derived parent habits.

## 5.4 Streaks and consistency

- **FR-STR-001:** Forge shall show current streak, longest streak, consistency, perfect days, perfect weeks, perfect months, and lifetime statistics.
- **FR-STR-002:** Streaks shall use completed scheduled occurrences, not calendar days for schedules that are not daily.
- **FR-STR-003:** The current open occurrence shall not break a streak until its due window closes.
- **FR-STR-004:** Excused occurrences shall be neutral bridges: excluded from the denominator and shall neither extend nor break a streak.
- **FR-STR-005:** Unlogged closed occurrences shall not count as success and shall break a streak.
- **FR-STR-006:** Anti-habit success shall count only when explicitly logged.
- **FR-STR-007:** Schedule edits shall be effective-dated; they shall not rewrite past obligations unless the user deliberately applies the change retroactively.

## 5.5 Milestones and rewards

- **FR-MIL-001:** Forge shall support habit completion, habit measurable-total, consistency, and global completion milestones.
- **FR-MIL-002:** Users shall be able to define additional thresholds for measurable habits.
- **FR-MIL-003:** Built-in milestone definitions shall be versioned.
- **FR-MIL-004:** Unlocks shall be permanent once legitimately earned, even if later history correction reduces the metric; the reward record shall show the metric and date at grant time.
- **FR-MIL-005:** Suspected sync duplication shall not grant milestones until entries are reconciled.
- **FR-REW-001:** Rewards shall include themes, animated backgrounds, profile badges, dashboard layouts, and cursor effects.
- **FR-REW-002:** Forge shall not include sound-pack rewards.
- **FR-REW-003:** Prestige themes shall be achievement-only and shall never be purchasable or unlockable with a generic currency.

## 5.6 Analytics and reporting

- **FR-ANA-001:** Analytics shall include heatmaps, completion percentage, streaks, best weekdays, trends, habit statistics, category statistics, global statistics, correlations, milestone progress, and lifetime summaries.
- **FR-ANA-002:** Weekly and monthly reports shall be generated locally.
- **FR-ANA-003:** Each natural-language insight shall include its supporting statistic, comparison interval, and sample size.
- **FR-ANA-004:** Claims that fail minimum data or confidence rules shall not be presented as findings.
- **FR-ANA-005:** Users shall be able to inspect calculation definitions from every metric.
- **FR-ANA-006:** Analytics shall distinguish success, explicit failure, unlogged, excused, not scheduled, and future states.
- **FR-ANA-007:** Parent habits shall be excluded from additive global totals by default to prevent double-counting, but may be viewed separately.

## 5.7 Timeline

- **FR-TIM-001:** A persistent timeline control shall allow selection of prior months and years.
- **FR-TIM-002:** Historical mode shall update dashboard cards, heatmaps, reports, milestones, statistics, Forge DNA, and projections to the selected effective cutoff.
- **FR-TIM-003:** Historical mode shall be visually distinct and read-only.
- **FR-TIM-004:** Users shall be able to compare the selected interval with its prior equivalent interval.
- **FR-TIM-005:** Original prediction snapshots and recalculated historical projections shall be labeled distinctly.

## 5.8 Desktop integrations

- **FR-DES-001:** Forge shall support Windows notifications, system tray operation, global quick-log shortcut, launch at sign-in, and a compact quick-log window.
- **FR-DES-002:** Focus session detection, coding-session reminders, stretch reminders, and eye-rest reminders shall be individually opt-in.
- **FR-DES-003:** Desktop observation shall use local, minimal signals and shall never capture keystroke contents, document contents, screenshots, browsing history, or source code.
- **FR-DES-004:** Reminders shall respect quiet hours, focus-assist state where available, full-screen applications, snooze state, and notification rate limits.

## 5.9 Accounts, sharing, managers, and sync

- **FR-ACC-001:** MVP shall work without an account.
- **FR-ACC-002:** The data model shall support future Google authentication and multiple devices.
- **FR-MGR-001:** Managers shall be Forge account holders.
- **FR-MGR-002:** A user shall explicitly choose the shared habits and statistics visible to each manager.
- **FR-MGR-003:** View permission and lock-history permission shall be separate grants.
- **FR-MGR-004:** A manager shall not edit habits, modify progress, or complete occurrences.
- **FR-MGR-005:** Manager access, lock changes, consent, and revocation shall be auditable.
- **FR-SYN-001:** Cloud synchronization shall occur automatically when connectivity returns.
- **FR-SYN-002:** Sync shall be resumable, idempotent, encrypted in transit, and tolerant of out-of-order operations.
- **FR-SYN-003:** Conflicts shall be resolved deterministically when safe and surfaced when user intent cannot be inferred.

## 5.10 Import, export, backup, and recovery

- **FR-DAT-001:** Users shall export all user data to a documented, human-readable archive.
- **FR-DAT-002:** Users shall export selected analytics as CSV and visual reports as PDF after 1.0.
- **FR-DAT-003:** Forge shall create automatic local backups before database migration and on a configurable schedule.
- **FR-DAT-004:** Restore shall validate archive integrity and preview affected records.
- **FR-DAT-005:** Data import shall use a staged preview with validation and duplicate detection.

---

# 6. Non-functional Requirements

## 6.1 Performance

- Cold launch to interactive dashboard: target under 1.5 seconds at the 95th percentile on a supported mid-range Windows device with 5 years of history.
- Warm launch: target under 700 milliseconds at the 95th percentile.
- Progress logging feedback: visual acknowledgement within 50 milliseconds; durable local commit within 200 milliseconds at the 95th percentile.
- Route transition: meaningful content within 150 milliseconds when cached.
- Timeline scrub preview: update within 100 milliseconds using cached aggregates; commit full detail within 500 milliseconds after the user stops moving the control.
- Heatmap rendering: 10 years of daily cells under 300 milliseconds.
- Report generation: under 2 seconds for ordinary datasets and under 5 seconds for 20 years/100 habits.
- Background analytics must yield to logging and navigation.

## 6.2 Reliability and data integrity

- Local writes shall be transactional.
- SQLite write-ahead logging shall be enabled unless platform validation shows a reason not to.
- Each migration shall be versioned, forward-tested, rollback-planned, and preceded by a backup.
- The application shall recover safely from interruption during sync, report generation, or analytics recalculation.
- Derived data may be rebuilt from canonical entities and progress events.
- Canonical progress shall never depend solely on caches or generated summaries.
- Backup restore tests and migration tests are release gates.

## 6.3 Scalability targets

The architecture shall remain responsive with:

- 500 active/archived habits.
- 50 categories.
- 25 years of daily history.
- 2 million progress event rows.
- 20 devices per account after sync launch.
- 50 manager/share relationships.

These are engineering limits, not recommended user-interface densities.

## 6.4 Maintainability

- Domain rules shall be framework-independent and covered by deterministic tests.
- Feature modules shall not query SQLite directly from React components.
- UI components shall not calculate canonical streaks, levels, correlations, or milestones.
- Cross-module dependencies shall follow the layering defined in Section 13.
- Every material product decision shall have an ADR.
- Database, sync envelope, analytics formula, and theme manifest formats shall be versioned.

## 6.5 Privacy

- Tracking data remains local unless the user enables cloud functionality.
- Telemetry is disabled by default in MVP and opt-in thereafter.
- Desktop activity signals are processed locally and retained only as aggregate focus sessions unless the user chooses otherwise.
- Sensitive exports must warn the user that the archive contains behavioral data.

## 6.6 Compatibility

- MVP: Windows 10 22H2 and Windows 11 on x64.
- 1.0: Windows 11 x64 and ARM64; Windows 10 support should follow the active Tauri/WebView support policy.
- Display: minimum 1280×720 usable area; optimized for 1440×900 through 4K and multiple monitors.
- Scaling: 100%–250% Windows display scale.
- Offline clock changes, daylight-saving transitions, and timezone travel must not corrupt occurrence boundaries.

## 6.7 Observability

- Structured local logs with redaction.
- User-accessible diagnostic bundle excluding habit names/notes by default.
- Health checks for database integrity, migration state, background jobs, and sync cursor.
- Performance tracing must use anonymous operation identifiers, never habit content.

---

# 7. Complete Feature List

## 7.1 Tracking

- Daily dashboard and quick log.
- Binary and measurable habits.
- Positive habits and anti-habits.
- Daily, weekly, monthly, X-per-week, and selected-weekday schedules.
- Categories, icons, colors, descriptions, and notes.
- Parent habits and up to three levels of sub-habits.
- Additive measurable entries, direct corrections, occurrence notes, and history editing.
- Archive, restore, reorder, duplicate, and delete workflows.
- Effective-dated schedule and target changes.
- Explicit success, failure/occurrence, excusal, and unlogged states.

## 7.2 Motivation

- Current and longest streaks.
- Consistency score.
- Perfect day/week/month history.
- Forge Level and level progression.
- Habit, measurable, consistency, and global milestones.
- Reward gallery and unlock history.
- Approximately 48 built-in themes.
- Animated backgrounds, badges, layouts, and cursor effects.
- Calm completion motion and milestone ceremonies.

## 7.3 Understanding

- Year and multi-year contribution heatmaps.
- Dashboard summaries.
- Weekly and monthly reports.
- Habit, category, and global analytics.
- Best weekdays and time-of-period patterns.
- Trend analysis and comparisons.
- Correlation engine.
- Explainable Forge Insights.
- Forge DNA behavioral summaries.
- Milestone and consistency projections.
- Risk detection and forecast intervals.
- Historical timeline and side-by-side comparison.

## 7.4 Desktop experience

- System tray and quick-log window.
- Global keyboard shortcut.
- Windows notifications.
- Optional focus-session detection.
- Optional long coding/work session reminders.
- Stretch, hydration, and eye-rest reminders.
- Launch at sign-in.
- Quiet hours and full-screen suppression.
- Multi-window support after 1.0 for detached analytics.

## 7.5 Data stewardship

- Offline-first local database.
- Automatic local backup.
- Full data export.
- Import preview and duplicate detection.
- Database health diagnostics.
- Future encrypted cloud synchronization.
- Future Google sign-in and multiple devices.
- Future scoped sharing and manager locks.
- Auditable permissions and history locks.

---

# 8. Information Architecture

Forge uses six primary product areas:

1. **Today:** operational workspace for current logging.
2. **Habits:** habit library, categories, schedules, and detail.
3. **Analytics:** exploratory charts, correlations, DNA, and reports.
4. **Timeline:** historical dashboard and comparison.
5. **Rewards:** Forge Level, milestones, themes, badges, layouts, and effects.
6. **Settings:** preferences, desktop integrations, data, accessibility, account, and sharing.

### Content hierarchy

```text
Forge
├── Today
│   ├── Dashboard
│   ├── Quick Log
│   └── Weekly Summary
├── Habits
│   ├── All Habits
│   ├── Category Views
│   ├── Habit Detail
│   ├── Habit Editor
│   └── History Editor
├── Analytics
│   ├── Overview
│   ├── Reports
│   ├── Correlations
│   ├── Forge DNA
│   └── Explorer
├── Timeline
│   ├── Historical Dashboard
│   └── Compare
├── Rewards
│   ├── Forge Level
│   ├── Milestones
│   ├── Themes
│   ├── Badges
│   ├── Layouts
│   └── Effects
└── Settings
    ├── General
    ├── Appearance
    ├── Notifications
    ├── Desktop Assistance
    ├── Accessibility
    ├── Data and Backups
    ├── Account and Sync
    ├── Sharing and Managers
    ├── Privacy
    └── About and Diagnostics
```

### Global context

The application shell maintains:

- Current user/workspace.
- Effective date or selected historical cutoff.
- Comparison interval.
- Online/offline and sync state.
- Active theme and density.
- Command palette.
- Background job status.

Changing the effective date affects all analytical content. It does not affect Settings, the habit editor, or reward ownership.

---

# 9. Navigation

## 9.1 Primary shell

The default wide layout consists of:

- A draggable 32-pixel title bar with window controls.
- A 216-pixel collapsible left rail.
- A flexible content canvas.
- An optional 320-pixel right insights rail.
- A 32-pixel status strip shown only for offline sync issues, historical mode, locks, or background recovery.

The left rail shows Today, Habits, Analytics, Timeline, Rewards, and Settings. It also contains a small Forge Level indicator and account/local profile state. At widths below 1,100 pixels, the rail collapses to icons. At the minimum width, the right rail becomes a drawer.

## 9.2 Keyboard model

- `Ctrl+K`: command palette.
- `Ctrl+Shift+L`: compact quick-log window.
- `Ctrl+1` through `Ctrl+6`: primary areas.
- `G` then `T/H/A/L/R/S`: optional sequential navigation when focus is not in an input.
- `N`: create habit from Today or Habits.
- `E`: edit focused habit.
- `Space`: toggle/advance the focused binary item.
- `Enter`: open detail or submit focused measurable entry.
- Arrow keys: move within habit lists, heatmaps, tabs, and segmented controls.
- `Ctrl+Z`/`Ctrl+Shift+Z`: undo/redo current-session data commands where safe.
- `Esc`: close the topmost overlay or leave historical mode after confirmation if necessary.
- `?`: shortcut reference.

All shortcuts shall be discoverable and remappable after 1.0. No unmodified letter shortcut may fire while a text field, menu, dialog, or assistive technology interaction is active.

## 9.3 Command palette

Commands are grouped as Log, Navigate, Create, Analyze, Appearance, and System. Search tolerates aliases and typographical errors. Results show shortcut hints and state, such as “Log Reading +10 pages” or “Switch to Ember theme.” Destructive actions never execute directly from the palette without confirmation.

## 9.4 Deep links

Internal deep links shall identify a route and stable entity identifier. Future notification and share links open the target locally, then reconcile with sync. Links must never contain private notes or habit names in query parameters.

---

# 10. Screen-by-Screen UI Specification

## 10.1 First launch and onboarding

**Purpose:** establish value and create the first useful dashboard without requiring an account.

**Flow:**

1. Welcome screen: Forge mark, tagline, “Start locally” primary action, future “Sign in with Google” secondary action.
2. Philosophy choice: a brief explanation of habits and anti-habits.
3. Create first habits: up to three starter rows with name, type, schedule, tracking mode, and optional target.
4. Work style: optional desktop reminder presets; every integration is off until explicitly enabled.
5. Appearance: choose light/dark family and one of six starter themes.
6. Completion: land on Today with a shortcut tip.

Users can skip all setup except local profile creation. No carousel, forced tutorial, or account wall.

## 10.2 Today dashboard

**Purpose:** combine immediate logging with high-value context.

**Default grid:**

- Top row: greeting/date, timeline trigger, global quick-add, sync/local indicator.
- Main left column: Today’s Habits, occupying approximately 55% width.
- Main right column: Forge Level, nearest milestone, nearest theme, and prediction summary.
- Lower row: 12-month heatmap across full width.
- Bottom left: weekly summary and explainable insight.
- Bottom middle: most consistent habit.
- Bottom right: recent milestone progress.

**Today’s Habits card:**

- Group by category by default; allow schedule/order sorting.
- Each row shows icon, name, optional child progress, target, current value, compact streak, and state control.
- Binary habit action: one-click completion. Secondary menu offers incomplete, excused, note, and history.
- Binary anti-habit action: “Success” with clear abstinence wording in tooltip/accessibility label. Secondary action records “Occurred.”
- Measurable action: inline numeric entry with increment presets and a progress bar.
- Parent row expands children and displays derived state; it has no manual completion control.
- Completed rows remain visible but visually settle; “hide completed” is optional.

**Empty states:**

- No habits: focused “Create your first habit” state.
- No habits due: “Nothing scheduled today” with optional upcoming list.
- Historical mode: controls disabled and banner states selected date and return action.

**Customization:**

- Cards can be reordered, resized among predefined spans, hidden, or restored.
- Layout customization uses a dedicated edit mode to prevent accidental drag.
- Default layout remains recoverable.

## 10.3 Quick-log window

A frameless, always-on-top optional window opened from the tray or global shortcut.

- Search field focused on open.
- Shows due and recently used habits.
- Supports fuzzy search, keyboard selection, binary toggles, anti-habit explicit success, measurable numeric entry, and undo.
- Closes after logging when “single action mode” is enabled; otherwise remains for batch entry.
- Does not show analytics or reward ceremonies.
- Must complete common actions without loading the full dashboard.

## 10.4 Habits library

**Views:** table, grouped list, and compact cards.

**Filters:** active/archived, category, habit/anti-habit, binary/measurable, schedule, parent/child, completion state, and text search.

**Columns in table mode:** habit, category, schedule, today/current period, current streak, consistency, nearest milestone, updated time.

Bulk operations support category change, archive, reminder change, and export. Bulk deletion is deliberately excluded from MVP.

## 10.5 Habit creation and editor

A large modal or dedicated route with a live summary panel.

**Sections:**

1. Identity: name, icon, color, category, type.
2. Tracking: binary or measurable; target; unit; additive/direct logging preference.
3. Schedule: one of the five supported schedule types, week start, active dates.
4. Structure: optional parent and child management.
5. Detail: description and private notes.
6. Milestones: built-in thresholds and custom measurable thresholds.
7. Reminders: due-window and desktop options.
8. Advanced: timezone behavior, history application, archive.

Changing schedule, target, timezone policy, type, or measurement unit when history exists opens a “Change from…” dialog:

- Apply from today (default).
- Apply from a selected future/past effective date.
- Rewrite all history (advanced, destructive, unavailable in a locked range).

The preview explains affected obligations and analytics.

## 10.6 Habit detail

Header includes identity, current-period control, streak, consistency, edit action, and historical-mode indicator.

Tabs:

- **Overview:** heatmap, target progress, key metrics, strongest correlations, nearest milestones, recent notes.
- **History:** calendar/table editor with filters and batch date selection.
- **Statistics:** completion, measurable totals, weekday profile, trend, distribution, and lifetime.
- **Correlations:** ranked positive/negative relationships with evidence.
- **Milestones:** earned and upcoming habit-specific achievements.
- **Structure:** parent/children and contribution to parent state.

## 10.7 History editor

The editor provides month calendar and ledger views.

- Calendar cells encode complete, partial, explicit failure/occurrence, unlogged, excused, not scheduled, and locked.
- Selecting one or multiple cells opens a contextual editor.
- Measurable entries show component entries and total.
- Every edit shows its effective date and may include a reason.
- Locked cells show manager, scope, lock date, and audit link.
- Batch edits present a count and preview before commit.
- Retroactive edits trigger a non-blocking recalculation status.

No color alone communicates state. Tooltips and accessible labels state exact values.

## 10.8 Categories

Master-detail layout:

- Left: ordered category list with icon, color, active-habit count, and consistency.
- Right: category description, habits, heatmap, completion trend, and milestones.
- Create/edit uses an inline panel.
- Delete requires reassignment or Uncategorized.

## 10.9 Analytics overview

Top filter bar controls interval, categories, habits, schedule type, and comparison. Saved analytic views are post-1.0.

Default sections:

- Completion and consistency KPIs.
- Global heatmap.
- Weekly/monthly trend.
- Category comparison.
- Best weekdays.
- Most improved and most stable habits.
- Milestone velocity.
- Correlation highlights.
- Prediction summary.

Charts support keyboard inspection, data-table alternatives, tooltips with exact values, and export after 1.0.

## 10.10 Reports

Report library lists weekly and monthly reports by period and status.

Each report contains:

- Executive summary.
- Completion and logging coverage.
- Perfect periods.
- Habit gains and declines.
- Category distribution.
- Strongest evidence-backed insight.
- Correlation changes where statistically eligible.
- Milestone progress.
- Forward projection.
- Data quality note.

Every prose statement has an “Evidence” disclosure. Reports are regenerated when relevant history changes and are labeled “Revised.” The prior generated version may be retained as an audit snapshot.

## 10.11 Correlations

Three-pane desktop explorer:

- Left: outcome habit and event definition.
- Center: ranked relationship graph or table.
- Right: evidence panel for the selected relationship.

Controls select same-day or lag, success or explicit failure outcome, interval, category scope, minimum sample threshold, and confounder adjustment level.

The evidence panel includes:

- Plain-language statement.
- Conditional probabilities.
- Relative lift and absolute percentage-point difference.
- Sample sizes.
- Confidence interval and adjusted significance.
- Eligibility dates and excluded unknowns.
- “Correlation is not causation” explanation.

Network visualization is optional and never the only representation.

## 10.12 Forge DNA

Forge DNA is a set of 3–8 evidence cards, not an opaque personality label.

Groups:

- “You tend to succeed when…”
- “You tend to struggle when…”
- “Your strongest routines…”
- “Your recent shift…”

Each card contains a claim, metric, interval, confidence, sample size, affected habits/categories, and a direct link to source analytics. Users can dismiss irrelevant cards; dismissal affects presentation, not source data.

## 10.13 Timeline

The Timeline route and global compact control share the same effective-date state.

- Scrubber shows years at the upper scale and months at the lower scale.
- Keyboard left/right moves one month; Shift moves one year; Home returns to earliest data; End returns to Today.
- Markers indicate first habit, major milestones, theme unlocks, and material data gaps.
- While dragging, dashboard cards use precomputed monthly summaries.
- On release, precise historical calculations load.
- A split comparison mode pins two cutoffs or equivalent periods.

Historical mode uses a clear border/accent, date badge, and disabled logging controls. The theme remains the current owned theme; the screen may optionally show the theme that was active then without changing ownership or settings.

## 10.14 Rewards and Forge Level

Header shows current Forge Level, progress to next level, recent consistency contribution, and earned prestige.

Tabs:

- Level journey.
- Milestones.
- Themes.
- Animated backgrounds.
- Badges.
- Dashboard layouts.
- Cursor effects.

Locked rewards show exact requirements unless designated secret. Secret rewards describe the behavior class without revealing the exact threshold. Prestige theme cards cannot show purchase affordances.

## 10.15 Theme gallery

Grid cards preview the full token palette in a mini-dashboard. Filters include owned, locked, light, dark, dynamic, calm, vivid, and prestige. Selecting an owned theme previews it immediately; Apply persists. Selecting a locked theme opens its requirement and current progress.

## 10.16 Settings

**General:** launch behavior, week start, date/time format, default due-window interpretation, density.  
**Appearance:** theme, motion, background, effects, font scale, high contrast.  
**Notifications:** per-habit reminders, report notifications, quiet hours, rate limits.  
**Desktop Assistance:** focus detection and wellness reminders with privacy explanation.  
**Accessibility:** reduced motion, contrast, focus emphasis, large targets, chart patterns, screen-reader verbosity.  
**Data and Backups:** database health, backup schedule, export, import, restore.  
**Account and Sync:** future authentication, devices, sync status, encryption recovery.  
**Sharing and Managers:** future invitations, scopes, lock consent, audit.  
**Privacy:** telemetry, diagnostics, desktop signal retention.  
**About:** version, licenses, update channel, release notes.

## 10.17 Sync and conflict center

Hidden when healthy. When required, it lists conflicts by entity, field, devices, recorded times, and safe previews. Users choose one version or merge compatible text. Progress conflicts show a timeline of source events and never silently discard additive measurable entries.

## 10.18 Notifications and ceremonies

- Completion uses 120–220 ms motion and a subtle color fill.
- Perfect-day recognition appears once, is dismissible, and does not block logging.
- Milestone/theme unlock ceremony lasts no more than 2.5 seconds, can be skipped, and respects reduced motion.
- Notifications use neutral action labels: Log, Snooze, Open Forge.
- A maximum of one wellness notification per configured minimum interval prevents stacking.

---

# 11. Database Design

## 11.1 Persistence strategy

SQLite is the canonical local store. Canonical user data is normalized; expensive analytics use rebuildable aggregate and snapshot tables. All identifiers are UUIDv7-compatible strings generated locally. Times are stored as UTC instants; effective calendar dates and timezone identifiers are stored explicitly where schedule semantics require them.

Fixed precision measurable values are stored as scaled integers plus a scale, or as canonical decimal strings validated by the domain layer. IEEE floating-point values must not be canonical for user-entered measurement totals.

Each synchronizable record includes:

- Stable identifier.
- Owner/workspace identifier.
- Created and updated instants.
- Originating device identifier.
- Revision/version.
- Optional deletion tombstone.
- Sync state.

## 11.2 Core entities

### Identity and workspace

| Entity | Key fields | Notes |
|---|---|---|
| `UserProfile` | id, display name, locale, timezone, week start, created time | Exists locally without an account. |
| `AccountLink` | id, profile id, provider, provider subject, linked time | Post-MVP; provider subject encrypted/secured. |
| `Workspace` | id, owner profile id, name, created time | One default personal workspace; supports future organizations. |
| `Device` | id, account id, name, platform, last seen, revoked time | Post-MVP sync identity. |
| `UserPreference` | id, profile id, key, typed value, revision | Only for simple preferences; structured settings use dedicated entities. |

### Habits and scheduling

| Entity | Key fields | Notes |
|---|---|---|
| `Category` | id, workspace id, name, icon, color token, description, order, archived time | Name unique among active categories per workspace, case-insensitive. |
| `Habit` | id, workspace id, category id, parent id, kind, tracking mode, name, description, private notes, icon, color, start/end dates, order, archived time | Parent graph validated acyclic; maximum depth 3. |
| `HabitRevision` | id, habit id, effective-from date, recorded time, schedule revision id, target revision id, changed fields, actor | Preserves effective-dated semantics. |
| `ScheduleRevision` | id, habit id, kind, interval count, weekdays mask, week start, month-day policy, timezone policy, effective-from/to | Only MVP-supported schedule kinds allowed. |
| `TargetRevision` | id, habit id, target decimal, unit id, aggregation mode, effective-from/to | Aggregation mode is per occurrence for MVP. |
| `UnitDefinition` | id, workspace/global scope, name, symbol, decimal scale, dimension | Supports glasses, pages, km, minutes, and custom units. |
| `ReminderRule` | id, habit id, trigger, local time, offset, days, enabled, quiet-hours behavior | Desktop only in MVP. |

### Occurrences and progress

| Entity | Key fields | Notes |
|---|---|---|
| `Occurrence` | id, habit id, schedule revision id, window start/end UTC, local period key, required amount, status cache | Materialized lazily and deterministically; status cache rebuildable. |
| `ProgressEvent` | id, occurrence id, habit id, event kind, decimal amount, effective date, recorded time, actor, device, source, note id, supersedes id, sync operation id | Append-oriented canonical audit stream. |
| `OccurrenceResolution` | id, occurrence id, resolution, resolved total, success flag, calculated revision, calculated time | Rebuildable projection from events. |
| `OccurrenceNote` | id, occurrence id, encrypted/plain local content, created/updated time, actor | Private by default and excluded from manager sharing unless explicitly allowed. |
| `EditAudit` | id, entity type/id, actor, before hash, after hash, reason, effective date, recorded time | Required for history edits and manager-relevant changes. |

### Milestones, levels, and rewards

| Entity | Key fields | Notes |
|---|---|---|
| `MilestoneDefinition` | id, version, scope, metric, threshold, unit, title, reward id, prestige tier, active | Built-in or user-defined. |
| `MilestoneProgress` | definition id, subject id, current value, evaluated through, calculation revision | Rebuildable. |
| `MilestoneAward` | id, definition id, subject id, awarded time, effective achievement date, evidence snapshot id, revoked reason | Normally permanent; revocation reserved for corruption/duplication. |
| `LevelLedger` | id, profile id, effective date, source type/id, points, rule version | Internal deterministic progression ledger. |
| `LevelSnapshot` | profile id, level, cumulative points, calculated through, rule version | Rebuildable. |
| `RewardDefinition` | id, type, key, title, rarity, requirement, asset manifest version | No price field for achievement-only rewards. |
| `RewardOwnership` | id, profile id, reward id, granted time, source award id | Durable ownership. |
| `EquippedReward` | profile id, slot, reward id, updated time | Theme, background, badge, layout, cursor. |

### Analytics

| Entity | Key fields | Notes |
|---|---|---|
| `DailyAggregate` | subject type/id, local date, eligible, completed, partial, explicit failure, unlogged, measurable total, revision | Subject may be habit, category, or global. |
| `PeriodAggregate` | subject type/id, period kind/key, same metrics, perfect flag, revision | Week, month, quarter, year. |
| `CorrelationResult` | outcome habit id, predictor habit id, lag, event definitions, interval, sample counts, probabilities, effect sizes, confidence interval, p/q values, model version, revision | Rebuildable and expiry-aware. |
| `InsightRecord` | id, type, subject, period, template key, parameters, evidence snapshot id, confidence, status, generated time, revision | Text is rendered from versioned templates. |
| `EvidenceSnapshot` | id, metric definitions, values, sample sizes, filters, interval, source revision hash | Immutable support for awards/reports. |
| `DnaSnapshot` | id, profile id, cutoff date, statement ids, model version, source revision hash, generated time | Historical and current snapshots. |
| `PredictionSnapshot` | id, subject, prediction type, cutoff date, horizon, point estimate, lower/upper bounds, assumptions, evidence id, model version, generated time, is_original | Supports original versus recalculated views. |
| `ReportSnapshot` | id, kind, period, generated time, source revision hash, content manifest, supersedes id | Report content references insights/evidence rather than storing untraceable prose. |
| `AnalyticsJob` | id, job kind, affected range, priority, state, cursor, error, started/completed time | Resumable background calculation. |

### Desktop and focus

| Entity | Key fields | Notes |
|---|---|---|
| `DesktopIntegrationSetting` | profile id, integration key, enabled, configuration, consent version | Each capability requires separate consent. |
| `FocusSession` | id, profile id, start/end, detection source, confidence, user-corrected | Stores duration/context class, not application content. |
| `ReminderDelivery` | id, rule/integration id, scheduled/delivered/action times, action, suppression reason | Supports rate limiting and diagnostics. |

### Sharing, managers, sync

| Entity | Key fields | Notes |
|---|---|---|
| `ShareGrant` | id, owner account id, manager account id, scope, visible fields, granted/revoked times | Post-MVP; least privilege. |
| `LockConsent` | id, share grant id, scope, date policy, consent text version, granted/revoked times | Separate from viewing permission. |
| `HistoryLock` | id, consent id, manager id, effective date range, created/released times, reason | Cannot exceed active consent scope. |
| `AccessAudit` | id, actor, action, target, time, device, metadata | Append-only, visible to owner. |
| `SyncOperation` | id, workspace id, device id, entity, operation kind, base version, hybrid logical time, payload hash, state | Payload encrypted server-side after cloud launch. |
| `SyncCursor` | workspace/device id, last server sequence, last pull/push, state | Resumable synchronization. |
| `ConflictRecord` | id, entity/field, local operation, remote operation, conflict kind, resolution, resolved time/actor | Keeps both candidates until resolution. |

## 11.3 Indexing and constraints

Required logical indexes:

- Habit by workspace, archived state, category, and order.
- Habit parent identifier.
- Schedule revision by habit and effective date range.
- Occurrence unique by habit and local period key.
- Occurrence by window end and status.
- Progress event by occurrence and recorded time.
- Progress event by habit and effective date.
- Daily aggregate unique by subject/date/revision.
- Correlation result by outcome, interval, and absolute strength.
- Awards by profile/definition and effective date.
- Sync operations by state/device/hybrid time.
- Share and lock records by owner, manager, scope, and active state.

Constraints:

- Parent and child must share a workspace.
- Parent graph must be acyclic.
- Schedule and target effective ranges for one habit must not overlap.
- Decimal scales must be compatible with unit definition.
- History locks must be contained within active consent.
- Reward ownership must be unique by profile/reward.
- A milestone award must reference immutable evidence.
- Tombstoned entities cannot accept new domain mutations except restoration.

## 11.4 Canonical versus derived data

Canonical:

- Profiles, habits, revisions, categories, progress events, notes, consent, locks, reward awards, and sync operations.

Derived/rebuildable:

- Materialized future occurrences.
- Occurrence resolutions.
- Daily/period aggregates.
- Current streaks and consistency.
- Milestone progress.
- Level snapshots.
- Correlations, insights, DNA, predictions, and report renderings.

Permanent awards and reward ownership are canonical after grant, even though qualification uses derived calculations.

## 11.5 Prisma and Tauri decision

Tauri does not provide a Node.js runtime to the React webview, while the standard Prisma Client depends on a supported JavaScript runtime and native query engine. Packaging a Node sidecar solely to run Prisma would increase application size, update complexity, attack surface, and failure modes.

Therefore:

- **Prisma Schema and Prisma Migrate are recommended as build-time schema definition and migration-authoring tools.**
- **Runtime database access shall occur behind Tauri commands in Rust using a supported SQLite library such as SQLx or rusqlite.**
- Generated migration SQL is reviewed, versioned, and applied by the Rust migration runner.
- Domain types are generated or validated from a shared schema contract to prevent drift.
- React never imports Prisma Client.

If “Prisma as the runtime ORM” is a strict product requirement, the alternative is a packaged Node sidecar with authenticated local IPC. That alternative requires a separate ADR and security review and is not recommended.

---

# 12. Textual Entity Relationship Diagram

```text
UserProfile 1 ── owns ── * Workspace
UserProfile 1 ── uses ── * Device
UserProfile 1 ── earns ── * MilestoneAward
UserProfile 1 ── owns ── * RewardOwnership
UserProfile 1 ── has ── 1 LevelSnapshot

Workspace 1 ── contains ── * Category
Workspace 1 ── contains ── * Habit
Workspace 1 ── emits ── * SyncOperation

Category 1 ── classifies ── * Habit
Habit 0..1 ── parent-of ── * Habit
Habit 1 ── has ── * HabitRevision
Habit 1 ── has ── * ScheduleRevision
Habit 1 ── has ── * TargetRevision
Habit 1 ── schedules ── * Occurrence
Habit 1 ── has ── * ReminderRule

Occurrence 1 ── receives ── * ProgressEvent
Occurrence 1 ── has ── 0..1 OccurrenceResolution
Occurrence 1 ── has ── 0..1 OccurrenceNote

MilestoneDefinition 1 ── tracks ── * MilestoneProgress
MilestoneDefinition 1 ── produces ── * MilestoneAward
MilestoneDefinition 0..1 ── unlocks ── 1 RewardDefinition
MilestoneAward 1 ── supports ── 0..* RewardOwnership
RewardDefinition 1 ── owned-through ── * RewardOwnership

Habit/Category/Workspace 1 ── aggregates-to ── * DailyAggregate
Habit/Category/Workspace 1 ── aggregates-to ── * PeriodAggregate
Habit 1 ── outcome-in ── * CorrelationResult
Habit 1 ── predictor-in ── * CorrelationResult

EvidenceSnapshot 1 ── supports ── * InsightRecord
EvidenceSnapshot 1 ── supports ── * PredictionSnapshot
EvidenceSnapshot 1 ── supports ── * MilestoneAward
DnaSnapshot * ── references ── * InsightRecord
ReportSnapshot * ── references ── * InsightRecord

Account 1 ── grants ── * ShareGrant ── received-by ── 1 Manager Account
ShareGrant 1 ── may-have ── 0..1 LockConsent
LockConsent 1 ── authorizes ── * HistoryLock
ShareGrant/LockConsent/HistoryLock 1 ── produces ── * AccessAudit

Device 1 ── creates ── * SyncOperation
SyncOperation * ── may-form ── * ConflictRecord
```

Polymorphic analytics and audit references must be implemented through validated subject type/identifier pairs or explicit join tables; raw unvalidated polymorphic foreign keys are not acceptable.

---

# 13. Folder Structure

## 13.1 Technology baseline

The recommended repository is a single Tauri application with feature-oriented frontend modules and layered Rust crates/modules. The approved baseline is:

| Concern | Technology | Architectural role and decision |
|---|---|---|
| Desktop shell | Tauri | Owns native windows, process lifecycle, capabilities, secure IPC, tray, notifications, global shortcuts, updater, and access to Rust services. |
| Frontend | React with strict TypeScript | Renders the application and manages interaction. React components do not directly own persistence or canonical domain rules. |
| Styling | Tailwind CSS | Implements semantic-token-driven layout and utility styling. Theme colors are exposed as CSS custom properties so utilities do not contain theme-specific color literals. |
| Component foundation | shadcn/ui | Provides accessible, source-owned component primitives. Forge shall adapt these primitives to its design tokens and interaction standards instead of treating them as an unchangeable third-party visual system. |
| Motion | Framer Motion | Coordinates route, card, logging, layout, and reward transitions. All use passes through Forge motion presets that enforce duration, interruption, and reduced-motion behavior. |
| Routing | React Router | Owns route hierarchy, deep links, nested screens, route-level loading/error boundaries, and navigation restoration. |
| Persistent-state cache | TanStack Query | Caches query view models from Tauri and coordinates loading, staleness, invalidation, and background refresh. It is not the source of truth. |
| Ephemeral UI state | Zustand | Holds small cross-route interaction state that is neither canonical nor naturally represented by the URL. |
| Forms | React Hook Form with a TypeScript schema validator | Supports performant complex editors and shared validation contracts; authoritative validation still runs in Rust. |
| Local database | SQLite | Canonical offline store, transaction boundary, derived analytics store, and future synchronization operation log. |
| Schema/migrations | Prisma Schema and Prisma Migrate at build time | Defines relational intent and authors reviewed SQL migrations; standard Prisma Client is not used in the webview runtime. |
| Runtime data access | Rust SQLx or rusqlite, selected by ADR | Executes parameterized SQLite operations behind repositories and Tauri commands. SQLx is preferred if compile-time query validation and async integration prove reliable for packaged SQLite; rusqlite is preferred if simpler synchronous transaction control benchmarks better. Only one shall be selected. |
| General charts | Apache ECharts with Forge wrappers | Provides line, bar, area, scatter, distribution, and relationship charts. Every chart wrapper supplies semantic labels, a table alternative, theme tokens, export hooks, and deterministic tooltip formatting. |
| Heatmaps and dense custom visuals | Purpose-built SVG/canvas renderer | Avoids forcing contribution heatmaps and timeline cells into a general chart abstraction. It must expose a parallel semantic grid/table for accessibility. |

Package versions shall be pinned through the lockfile and updated deliberately. Major framework upgrades require migration notes and visual, accessibility, and performance regression passes.

## 13.2 Runtime architecture

The process and dependency flow is:

```text
React view
  → typed frontend command/query client
    → Tauri IPC allowlisted command
      → Rust application service
        → pure domain policy/calculation
          → repository/platform port
            → SQLite or Windows adapter
```

Responses travel back as versioned, serializable view models. Native events such as sync completion or notification action use a small typed event channel and cause query invalidation; they must not mutate React state behind the query layer.

Long-running analytics use background Rust jobs with cancellation and progress events. The webview remains responsible for presentation and interaction, while Rust remains responsible for canonical writes, security decisions, permissions, and deterministic calculations.

## 13.3 Styling and component conventions

- Tailwind configuration maps semantic utility names to CSS custom properties such as canvas, surface, primary text, accent, and heatmap intensity. Feature code shall not use raw palette values for product UI.
- shadcn/ui primitives are copied into `components/ui`, reviewed, and modified to meet Forge focus, density, motion, and Windows interaction requirements.
- Framer Motion usage is restricted to named presets: instant, micro, standard, layout, ambient, and ceremony. Feature components shall not introduce arbitrary spring or duration values.
- Data visualization colors come from chart tokens, not category/habit colors alone. When habit colors are shown, patterns, labels, or markers preserve distinguishability.
- CSS is the default for static visual styling. Framer Motion is used when interruption, orchestration, shared layout, or gesture state materially benefits the interaction.
- Window-specific components such as the quick logger reuse the same tokens and primitives but have independent route and query boundaries.

## 13.4 Repository layout

```text
Forge/
├── docs/
│   ├── adr/
│   ├── product/
│   ├── analytics/
│   └── data-dictionary/
├── prisma/
│   ├── schema
│   └── migrations/
├── public/
│   ├── fonts/
│   └── theme-previews/
├── src/
│   ├── app/
│   │   ├── providers/
│   │   ├── router/
│   │   ├── shell/
│   │   └── startup/
│   ├── features/
│   │   ├── today/
│   │   ├── habits/
│   │   ├── categories/
│   │   ├── history/
│   │   ├── analytics/
│   │   ├── correlations/
│   │   ├── insights/
│   │   ├── dna/
│   │   ├── predictions/
│   │   ├── timeline/
│   │   ├── rewards/
│   │   ├── themes/
│   │   ├── desktop/
│   │   ├── sharing/
│   │   ├── sync/
│   │   └── settings/
│   ├── components/
│   │   ├── ui/
│   │   ├── charts/
│   │   ├── data-display/
│   │   └── feedback/
│   ├── domain/
│   │   ├── contracts/
│   │   ├── calculations/
│   │   └── validation/
│   ├── infrastructure/
│   │   ├── tauri/
│   │   ├── query/
│   │   └── telemetry/
│   ├── styles/
│   │   ├── tokens/
│   │   ├── themes/
│   │   └── motion/
│   ├── test/
│   │   ├── factories/
│   │   ├── fixtures/
│   │   └── accessibility/
│   └── types/
├── src-tauri/
│   ├── capabilities/
│   ├── migrations/
│   └── src/
│       ├── application/
│       │   ├── commands/
│       │   ├── queries/
│       │   └── jobs/
│       ├── domain/
│       │   ├── habits/
│       │   ├── schedules/
│       │   ├── progress/
│       │   ├── streaks/
│       │   ├── milestones/
│       │   ├── levels/
│       │   ├── analytics/
│       │   ├── sharing/
│       │   └── sync/
│       ├── infrastructure/
│       │   ├── database/
│       │   ├── windows/
│       │   ├── notifications/
│       │   ├── crypto/
│       │   └── networking/
│       ├── interface/
│       │   └── tauri_commands/
│       └── support/
├── tests/
│   ├── end-to-end/
│   ├── migration/
│   ├── analytics-golden/
│   └── sync-scenarios/
└── tooling/
    ├── theme-validator/
    ├── fixture-generator/
    └── migration-check/
```

## 13.5 Dependency rules

- `components/ui` may not depend on features.
- Features may depend on shared components, typed application commands, and domain contracts.
- Frontend domain calculations may format or preview but may not become the canonical implementation of a rule also enforced by Rust.
- Tauri interface modules call application services; they do not contain domain policy.
- Domain modules do not depend on Tauri, SQLite, Windows APIs, or network clients.
- Infrastructure implements domain/application ports.
- Feature-to-feature imports must pass through a feature’s public interface.

---

# 14. Component Hierarchy

```text
ForgeApp
└── AppProviders
    ├── ErrorBoundary
    ├── ThemeProvider
    ├── AccessibilityProvider
    ├── QueryProvider
    ├── CommandProvider
    ├── TimelineProvider
    └── RouterProvider
        └── AppShell
            ├── TitleBar
            ├── NavigationRail
            ├── GlobalToolbar
            │   ├── EffectiveDateControl
            │   ├── CommandPaletteTrigger
            │   └── SyncStatus
            ├── RouteOutlet
            │   ├── TodayDashboard
            │   │   ├── DueHabitList
            │   │   │   └── HabitLogRow
            │   │   ├── ForgeLevelCard
            │   │   ├── NearestMilestoneCard
            │   │   ├── ThemeUnlockCard
            │   │   ├── ContributionHeatmap
            │   │   ├── WeeklySummaryCard
            │   │   └── PredictionCard
            │   ├── HabitLibrary
            │   ├── HabitDetail
            │   ├── AnalyticsWorkspace
            │   ├── ReportViewer
            │   ├── CorrelationExplorer
            │   ├── ForgeDnaView
            │   ├── TimelineWorkspace
            │   ├── RewardGallery
            │   └── SettingsWorkspace
            ├── InsightsRail
            ├── HistoricalModeBanner
            ├── JobStatusCenter
            └── ToastRegion
```

### Component responsibilities

- Smart route components retrieve view models and dispatch typed commands.
- Domain-aware feature components receive normalized state and callbacks.
- Shared visual components remain behavior-light and accessible.
- Charts accept data plus semantic labels; they never fetch data.
- Every chart has an associated tabular representation component.
- Motion wrappers centralize reduced-motion behavior and duration tokens.
- Dialogs use a single modal stack and restore focus to their invoker.

---

# 15. State Management

## 15.1 Recommended architecture

Use a hybrid model:

- **TanStack Query** for persisted/queryable application state returned by Tauri: habits, occurrences, aggregates, reports, rewards, and settings.
- **Zustand** for ephemeral cross-route UI state: selected timeline cutoff, dashboard edit mode, open panels, chart inspection, command palette, and temporary filters.
- **React local state** for component-only interaction.
- **React Hook Form plus schema validation** for complex editors.
- **Typed Tauri command client** as the only frontend mutation boundary.

Redux is not required because persistent domain state already has a query/cache lifecycle and most remaining client state is small and interaction-oriented. A single global store would duplicate SQLite, encourage direct mutation, and complicate invalidation.

## 15.2 Command/query separation

Queries return immutable view models with calculation revision metadata. Commands express intent, such as “record explicit anti-habit success” or “change schedule effective next Monday,” rather than generic record updates.

Command flow:

1. UI validates basic input.
2. Typed command crosses the Tauri boundary.
3. Application service loads canonical state.
4. Domain policy validates permissions, schedules, locks, and invariants.
5. One database transaction appends canonical changes and invalidation jobs.
6. Result returns new revision and affected query keys.
7. Frontend updates optimistically only for safe logging actions, then reconciles.

## 15.3 Cache and invalidation

- Query keys include workspace, entity, effective cutoff, interval, filters, and calculation revision.
- Logging invalidates current occurrence, today summary, affected daily/period aggregates, level preview, milestone progress, and prediction freshness.
- Expensive analytics show the prior result with a “Recalculating” indicator rather than blanking.
- Historical queries are cached by cutoff month and source revision.
- Cache persistence is optional and never authoritative.

## 15.4 Optimistic updates

Safe:

- Toggle a current binary habit.
- Add a current measurable increment.
- Reorder dashboard cards.

Not safe:

- Retroactive schedule rewrite.
- Batch history edit.
- Manager lock changes.
- Conflict resolution.
- Import/restore.

Failed optimistic commands visibly roll back and preserve the user’s input for retry.

---

# 16. Routing

Recommended React Router routes:

| Route | Purpose |
|---|---|
| `/today` | Current dashboard. |
| `/habits` | Habit library. |
| `/habits/new` | Habit creation. |
| `/habits/:habitId` | Habit overview. |
| `/habits/:habitId/history` | History editor. |
| `/habits/:habitId/statistics` | Habit analytics. |
| `/categories` | Category management. |
| `/analytics` | Global analytics overview. |
| `/analytics/reports` | Report library. |
| `/analytics/reports/:reportId` | Report viewer. |
| `/analytics/correlations` | Correlation explorer. |
| `/analytics/dna` | Forge DNA. |
| `/timeline` | Historical workspace. |
| `/rewards` | Forge Level and reward overview. |
| `/rewards/milestones` | Milestones. |
| `/rewards/themes` | Theme gallery. |
| `/settings/:section?` | Settings sections. |
| `/sync/conflicts` | Conflict center. |
| `/onboarding` | First-run setup. |

The effective cutoff and comparison interval should be encoded in query parameters for shareable internal navigation, but private names and notes must not be encoded. Modal editors may use nested routes when direct restoration is valuable. Unknown routes return a helpful local 404 with navigation actions.

Route guards cover onboarding completion, entity existence, future account requirements, and manager scope. Historical mode is not a separate copy of every route; it is global context applied only to routes that support it.

---

# 17. Theme Architecture

## 17.1 Token model

Themes are declarative manifests over semantic tokens, not arbitrary component styles.

Token groups:

- Surfaces: canvas, raised, overlay, inset.
- Text: primary, secondary, muted, inverse.
- Brand: primary, secondary, accent.
- State: success, partial, explicit-failure, unlogged, excused, locked.
- Borders and focus.
- Heatmap: empty plus five intensity steps.
- Charts: eight categorical series and positive/negative relationship colors.
- Motion: ambient gradient colors and opacity.
- Effects: shadow tint, glow tint, cursor trail, selection.

Most themes use 3–4 foundational colors, expanded algorithmically into accessible semantic shades. Theme validation shall reject insufficient text contrast, indistinguishable states, and unsafe focus colors.

## 17.2 Theme behavior

- Static theme changes complete within 180 ms using token interpolation where supported.
- Dynamic color movement is limited to large backgrounds and never affects text, input borders, heatmap meaning, or focus indicators.
- Ambient animation pauses when the window is not visible and is disabled by reduced motion, battery saver, or user preference.
- Themes may specify light, dark, or adaptive mode.
- User-selected accessibility overrides take precedence over theme aesthetics.

## 17.3 Built-in theme catalog

Forge should ship with 48 themes in four tiers. Names are product-level identifiers; final colors must pass contrast validation.

### Starter themes

1. **Graphite** — charcoal, warm gray, off-white, amber.
2. **Paper** — ivory, ink, stone, cobalt.
3. **Midnight** — navy-black, slate, ice, blue.
4. **Ember** — near-black, iron, ember orange, cream.
5. **Moss** — forest, sage, linen, clay.
6. **Arctic** — snow, pale blue, graphite, cyan.
7. **Plum** — aubergine, mauve, pearl, rose.
8. **Cobalt** — deep blue, royal blue, mist, white.
9. **Sandstone** — sand, sienna, charcoal, bone.
10. **Mono** — black, dark gray, light gray, white.
11. **Slate** — blue-gray, steel, frost, teal.
12. **Coffee** — espresso, walnut, cream, copper.

### Consistency unlocks

13. **Aurora** — midnight, teal, violet, mint; subtle dynamic gradient.
14. **Sakura** — ink, blush, petal, cream.
15. **Ocean Floor** — abyss, marine blue, aqua, pearl.
16. **Copper Patina** — charcoal, copper, verdigris, parchment.
17. **Solarized Forge** — deep teal, sand, gold, cyan.
18. **Lavender Haze** — plum-gray, lavender, lilac, white.
19. **Evergreen** — black-green, pine, moss, snow.
20. **Desert Night** — indigo, terracotta, sand, moonlight.
21. **Terminal** — near-black, phosphor green, gray, amber.
22. **Blueprint** — navy, blueprint blue, line white, coral.
23. **Rosewood** — burgundy, rosewood, blush, brass.
24. **Glacier** — ice, steel blue, graphite, turquoise.

### Advanced milestone unlocks

25. **Neon Rain** — black, electric violet, cyan, magenta; restrained moving glow.
26. **Golden Hour** — umber, amber, peach, cream; slow light shift.
27. **Deep Space** — black, indigo, nebula violet, star white.
28. **Biolume** — ocean black, emerald, cyan, pearl; subtle pulse.
29. **Volcanic Glass** — obsidian, smoke, lava, sulfur gold.
30. **Moon Garden** — midnight green, jade, moon white, orchid.
31. **Synthwave** — ink, purple, hot pink, cyan.
32. **Verdant Circuit** — charcoal, emerald, lime, ice.
33. **Stormfront** — storm blue, graphite, lightning white, electric blue.
34. **Frostfire** — navy, ice blue, ember, white.
35. **Amethyst Ore** — near-black, amethyst, lilac, silver.
36. **Crimson Alloy** — gunmetal, crimson, pale steel, white.

### Prestige-only themes

37. **Masterwork** — black iron, brushed gold, ivory, ember; major global milestone.
38. **Millennium** — obsidian, platinum, aurora blue, white; 1,000-day habit streak.
39. **Event Horizon** — absolute black, violet, blue-white, gold; long-term global consistency.
40. **Phoenix** — ash, scarlet, orange-gold, pearl; recovery-and-consistency prestige milestone.
41. **Crown of Glass** — ink, translucent pearl, spectral cyan, violet; broad milestone collection.
42. **Celestial Foundry** — cosmic navy, star gold, nebula rose, white; high Forge Level.
43. **Ancient Alloy** — deep bronze, oxidized teal, parchment, black; lifetime completion prestige.
44. **White Dwarf** — blue-black, brilliant white, pale cyan, silver; perfect-year achievement.
45. **Black Diamond** — black, graphite, diamond white, restrained violet; elite streak achievement.
46. **Prismatic Core** — near-black, spectral gradient, white, cobalt; multiple prestige achievements.
47. **Northern Crown** — polar night, emerald aurora, cyan, snow; elite consistency milestone.
48. **The Forge** — iron, flame gold, molten orange, white; highest composite achievement currently defined.

Prestige requirement examples are directional. Exact thresholds must be entered in the milestone registry and reviewed for attainability before release.

## 17.4 Theme assets

Themes reference versioned, locally packaged assets. No theme downloads are required for ownership or use. Animated backgrounds should be GPU-efficient CSS/WebGL/canvas assets with static fallbacks. Asset manifests include checksum, version, memory estimate, reduced-motion fallback, and supported contrast modes.

---

# 18. Reward System and Forge Level

## 18.1 Reward philosophy

Rewards recognize sustained behavior; they do not become a substitute for it. There is no loot box, purchasable currency, daily-login reward, streak freeze, or paid milestone bypass.

Rarity:

- Starter.
- Crafted.
- Refined.
- Masterwork.
- Legendary.

Rarity describes achievement difficulty, not monetary value.

## 18.2 Forge Level progression

Forge Level is the visible representation of long-term consistency. An internal deterministic point ledger may be used, but the product presents this only as level progress, source contributions, and long-term consistency—not as a spendable generic score.

### Earning rules

- Successful scheduled occurrence: 10 base points.
- Perfect day: 20 bonus points.
- Perfect week: 75 bonus points.
- Perfect month: 250 bonus points.
- Built-in habit milestone: 50–2,000 points by tier.
- Consistency milestone: 100–5,000 points by tier.
- Global milestone: 100–10,000 points by tier.
- Explicit progress entries that remain partial do not earn occurrence points until the occurrence succeeds.
- Parent habits do not earn base points when children already earn them.
- Excused, future, unlogged, and explicit-failure occurrences earn no points.

### Anti-gaming rules

- Base occurrence points are capped at 100 per local day.
- Only obligations created before the due window closes are eligible for perfect-period bonuses.
- Creating and deleting many trivial habits cannot raise the daily cap.
- Imported history may earn level credit after validation but does not trigger repeated ceremonies.
- Repeated edit/undo cycles operate on the same ledger source and cannot duplicate points.
- Sync operations are idempotent.

### Level curve

Level 1 begins at zero. Cumulative points required for level `L` are defined by a versioned monotonic curve approximately equivalent to `250 × (L − 1)^1.65`, rounded to a stable integer. The user interface shows current level, progress percentage, and estimated time to the next level. The exact curve must be stored as a rule version, not scattered through UI logic.

Levels are not capped for storage. Reward-bearing levels should be curated through at least Level 100. Later levels may grant badges or profile borders without implying that high-volume logging is inherently better.

### Rule changes

Level rule changes must not reduce a user’s displayed level. A migration either:

- Replays the ledger under the new curve and grants the greater of old/new level, or
- Grandfathers the old level and starts a new rule version from a documented baseline.

## 18.3 Milestone registry

Default habit completion thresholds: 10, 30, 50, 100, 250, 500, 1,000, 2,500, 5,000.  
Default streak thresholds: 7, 30, 100, 250, 365, 500, 1,000 days/eligible occurrences.  
Perfect-day thresholds: 7, 30, 100, 365, 1,000.  
Perfect-week thresholds: 4, 12, 26, 52, 104.  
Perfect-month thresholds: 3, 6, 12, 24, 60.  
Global completions: 100, 500, 1,000, 5,000, 10,000, 25,000, 100,000.

Measurable habit milestones use cumulative units, such as 100 km, 250 km, and 500 km. Unit changes require a conversion factor or begin a new measurement series; Forge shall not combine incompatible units.

## 18.4 Nearest reward selection

“Nearest milestone” and “nearest theme” must use estimated effort, not raw percentage alone:

- Recurring counts: remaining qualifying occurrences divided by recent eligible completion pace.
- Measurable totals: remaining units divided by robust recent daily/weekly rate.
- Streak-only rewards: remaining uninterrupted eligible occurrences.
- Composite rewards: slowest unmet requirement determines estimate.

Cards disclose the current value, target, estimate, and confidence.

---

# 19. Analytics Engine

## 19.1 Calculation architecture

Analytics run locally as prioritized, resumable jobs:

1. Resolve affected occurrences.
2. Rebuild daily aggregates.
3. Rebuild week/month/year aggregates.
4. Recalculate streaks, consistency, perfect periods, levels, and milestones.
5. Recalculate trends and reports.
6. Recalculate eligible correlations.
7. Generate insights and Forge DNA.
8. Refresh predictions.

Logging receives highest priority. Large history edits enqueue a range invalidation rather than recalculating synchronously.

## 19.2 Schedule semantics

The user’s configured IANA timezone and week start define due windows.

- **Daily:** one occurrence per local calendar day.
- **Selected weekdays:** one occurrence on each selected local weekday.
- **Weekly:** one occurrence within each user-defined week.
- **X times per week:** X distinct completion units within the week. By default, multiple measurable contributions may accumulate, but one day cannot satisfy more than one binary occurrence unless “allow multiple sessions per day” is explicitly introduced post-MVP.
- **Monthly:** one occurrence within each local calendar month.

For a monthly target on a date absent from a shorter month, the due boundary is the month’s last day. Daylight-saving changes use local date semantics, not fixed 24-hour duration.

## 19.3 Completion and adherence

Occurrence adherence:

- Binary: 100% on explicit success, otherwise 0%; excused is excluded.
- Measurable: minimum of total divided by target and 100%; excused is excluded.
- Anti-habit binary: 100% only on explicit abstinence success; explicit occurrence and unlogged are 0% for completion, but remain distinct data-quality states.

Interval completion percentage is the weighted sum of achieved required units divided by eligible required units. The default weight is equal per occurrence. A user may view unit-weighted measurable performance separately, but it must not silently replace occurrence completion.

Logging coverage is resolved, non-excused occurrences divided by eligible closed occurrences. Reports always show completion and logging coverage together when anti-habits or meaningful unknown data are present.

## 19.4 Streak rules

- Daily/weekday habits: consecutive eligible scheduled occurrences.
- Weekly/monthly: consecutive successful weeks/months.
- X-per-week: consecutive weeks meeting quota.
- A current open window is “in progress,” not successful or broken.
- Excused windows are neutral and omitted from the chain.
- Paused/archived ranges create a neutral boundary. Streak display states “paused at N” rather than pretending continuity through inactive time.
- Retroactive edits deterministically recalculate streak history.

## 19.5 Perfect periods

- Perfect day: all active, non-excused obligations whose due window ends that day are successful.
- Perfect week/month: every eligible obligation ending in the period is successful and logging coverage is 100%.
- A period with zero eligible obligations is “no obligations,” not perfect.
- Derived parents are excluded to prevent duplicate requirements.
- Open periods are “on track,” never perfect until closed.

## 19.6 Trends

Default trend methods:

- 7-day and 28-day rolling adherence for daily-frequency data.
- 4-week and 13-week rolling adherence for weekly data.
- Robust linear trend using Theil–Sen estimation when enough points exist.
- Period-over-period comparison for user-facing reports.
- Exponentially weighted moving average for recent direction.

A trend label requires:

- At least 4 comparable periods for weekly reporting or 3 months for monthly reporting.
- A practical change threshold of at least 5 percentage points for adherence or a domain-configured measurable effect.
- Sufficient logging coverage.

Labels are “improving,” “stable,” “declining,” or “insufficient data.” Statistical significance and practical importance are separate fields.

## 19.7 Heatmaps

Heatmaps support habit, category, and global scopes.

- Empty/no obligation: neutral outline.
- Unlogged: patterned/outlined unknown state.
- 0–24%, 25–49%, 50–74%, 75–99%, and 100%: five intensity steps.
- Explicit anti-habit occurrence can be inspected distinctly without an alarming default color.
- Locked history receives a small lock marker, not a different completion color.

Scale can be absolute adherence or relative measurable volume. The legend must identify the mode.

## 19.8 Best weekdays

Best weekday uses adherence across eligible occurrences by local weekday, with:

- Minimum 8 eligible observations per displayed weekday.
- Logging coverage shown.
- Confidence intervals.
- No ranking when intervals overlap heavily and the practical difference is below 5 points.

For weekly/monthly habits, completion day can be analyzed as behavior timing but must not be confused with scheduled-day adherence.

## 19.9 Lifetime statistics

Include:

- Eligible occurrences.
- Successful occurrences.
- Explicit failures/anti-habit occurrences.
- Unlogged occurrences.
- Excused occurrences.
- Measurable total and personal best period.
- Active time span.
- Current and longest streak.
- Overall and trailing-12-month consistency.
- Perfect periods.
- Milestones earned.
- Most consistent habit/category.

## 19.10 Explainable Forge Insights

Insights use versioned templates populated only from calculated evidence. No unconstrained language model is needed.

Example template:

> Reading improved by 14% this week (35 pages/day → 40 pages/day; 7 logged days in each period).

Each insight stores:

- Subject and metric.
- Current and baseline values.
- Absolute and relative difference.
- Time ranges.
- Eligible and logged sample counts.
- Calculation/model version.
- Confidence and practical significance.
- Exclusions or caveats.

Selection rules favor:

1. High confidence.
2. High practical importance.
3. Novelty compared with recent reports.
4. User relevance.
5. A balanced mix of positive, neutral, and constructive observations.

No report should manufacture a negative insight for balance.

## 19.11 Data-quality states

Analytics must visibly handle:

- Too little history.
- Low logging coverage.
- Schedule changed mid-period.
- Unit changed without conversion.
- Timezone discontinuity.
- Large import or history revision pending.
- Locked data.
- Sync conflict.

Results affected by unresolved conflict or pending rebuild display “Provisional.”

---

# 20. Correlation Engine

## 20.1 Purpose and boundaries

The engine identifies repeatable associations between tracked behaviors. It does not claim causation, diagnose conditions, or infer events from missing data.

## 20.2 Event definitions

For each eligible habit-date pair, the engine may derive:

- Success versus non-success.
- Explicit failure versus explicit success, excluding unknown.
- Adherence ratio for measurable habits.
- High/low measurable exposure relative to a personal baseline.
- Completion timing within weekly/monthly windows.

Anti-habit “undesired action occurred” uses only explicit occurrence records. Unlogged dates are unknown and excluded from occurrence correlations.

## 20.3 Candidate relationships

- Same-day predictor A → outcome B.
- Previous-day A → next-day B.
- Up to seven-day lags after 1.0.
- Weekly aggregated relationships for low-frequency habits.
- Focus-session duration or sleep-like measurable input as a predictor only when the user explicitly tracks or consents to it.

The MVP should compute same-day and one-day lag relationships.

## 20.4 Statistical methods

Binary-to-binary:

- Conditional probabilities.
- Absolute risk difference.
- Relative lift.
- Phi coefficient.
- Odds ratio with confidence interval.
- Fisher exact test for small cells; chi-square where appropriate.

Continuous-to-continuous:

- Spearman rank correlation by default.
- Robust regression slope after 1.0.

Continuous-to-binary:

- Point-biserial correlation or rank-based effect.
- Difference in median adherence with bootstrap confidence intervals.

Repeated time data is autocorrelated. The engine shall:

- Prefer block bootstrap confidence intervals.
- Compare like weekdays when weekday is a likely confounder.
- Offer adjusted models that include weekday, long-term trend, and seasonality after 1.0.
- Correct multiple comparisons using Benjamini–Hochberg false discovery rate.

## 20.5 Eligibility thresholds

A relationship is displayable only when:

- At least 30 paired eligible observations exist.
- Each binary condition has at least 10 observations.
- Outcome logging coverage is at least 80% for the interval.
- Adjusted q-value is at most 0.10 for “evidence-backed” status.
- The practical effect is at least 5 percentage points or 10% relative lift.

Relationships below significance may appear only in an explicitly labeled exploratory table, never in Forge DNA or headline insights.

## 20.6 User-facing statement

“Reading was 42% more likely on days after Gym (71% vs 50%; +21 percentage points; 84 paired days; 95% CI shown).”

The 42% value is relative lift: `(71 − 50) / 50`. Forge must always show the two underlying probabilities so a relative value cannot exaggerate a small baseline.

For anti-habits:

“Doom Scrolling was explicitly logged on 28% of days after less than 6 hours of Sleep versus 12% otherwise (+16 points; 64 resolved days).”

## 20.7 Ranking

Rank by a composite of:

- Confidence/reliability.
- Practical effect size.
- Recency stability.
- Sample size saturation.

Positive and negative lists are separate. “Negative” means inverse statistical association, not moral value. User-visible labels should say “supports” and “works against” where accurate.

## 20.8 Incremental recomputation

History changes mark relationships involving affected habits and overlapping lag windows stale. Jobs recompute only impacted pairs. Full recalculation runs after analytics model upgrades or large imports.

---

# 21. Forge DNA

## 21.1 Definition

Forge DNA is a concise, evidence-backed summary of the user’s strongest and most stable behavioral patterns. It is not a personality test, permanent identity, diagnosis, or AI-generated biography.

## 21.2 Evidence sources

- Eligible correlation results.
- Stable weekday effects.
- Category-level consistency.
- Recovery after missed periods.
- Time-of-week timing patterns.
- Long-term versus recent trend differences.
- Focus-session relationships when explicitly enabled.

## 21.3 Statement requirements

A DNA statement must:

- Reference a defined metric.
- Include the source time interval.
- Meet higher thresholds than ordinary exploratory analytics.
- Remain stable across at least two adjacent analysis windows or pass a stability score.
- Include sample size and confidence.
- Identify missing-data limitations.

Default eligibility:

- At least 90 days of data or 12 eligible weeks.
- Logging coverage at least 85%.
- Effect practical threshold at least 10 percentage points for binary outcomes.
- Adjusted q-value at most 0.05.
- Stability in at least 70% of rolling resamples.

## 21.4 Example cards

**You succeed when you exercise.**  
Reading completion was 21 percentage points higher on days after Gym (71% vs 50%; 84 paired days; stable in 79% of resamples).

**Sunday is your strongest reset day.**  
Your Sunday adherence averaged 88% versus 73% across other weekdays over 28 eligible Sundays.

**Short sleep aligns with a difficult next day.**  
Explicit Doom Scrolling occurrences were 16 points more common after Sleep below 6 hours (28% vs 12%; 64 resolved days).

## 21.5 Snapshot behavior

Current DNA refreshes after eligible data changes. Historical DNA has two views:

- **Original snapshot:** what Forge generated at that time using the data then recorded.
- **Recalculated as-of:** what the current model concludes using effective data through the selected cutoff.

The distinction prevents retroactive edits or improved models from pretending an old statement existed earlier.

## 21.6 User control

Users can:

- Expand evidence.
- Hide a statement.
- Exclude a habit from DNA while retaining ordinary analytics.
- Choose 90-day, 1-year, or lifetime emphasis.
- Disable DNA entirely.

Hiding does not change calculations or improve rewards.

---

# 22. Prediction Engine

## 22.1 Principles

- Forecast distributions, not false certainty.
- Prefer simple, robust models that are explainable.
- Backtest models on the user’s own history.
- Fall back to descriptive pace when data is sparse.
- Update after new data is committed and aggregates are current.
- Never promise a future streak; show probabilities and conditions.

## 22.2 Prediction types

### Time to milestone

For count/total milestones:

- Estimate pace from an exponentially weighted recent rate.
- Use a robust median rate as a fallback.
- Account for schedule frequency and eligibility.
- Provide median date and 50%/80% prediction interval.
- Return “No reliable estimate” when recent pace is zero or data is insufficient.

### Theme unlock

Resolve all milestone requirements. For composite unlocks, estimate each unmet requirement and use the latest likely completion date. Explain the limiting requirement.

### Projected completion rate

Use a Beta-Binomial model for binary adherence, optionally weighted toward recent periods. Show expected rate and credible interval for the next 4 weeks, quarter, and year where eligible.

### Measurable progress

Use robust trend plus weekday/weekly seasonality when supported. Never extrapolate negative totals. Detect target or unit changes and train only on compatible revisions.

### Future streak

Show:

- Probability of maintaining the current streak through the next 7/30 eligible occurrences.
- Expected distribution of streak length based on recent schedule-specific success probability.

Do not display “Your streak will be 40 days.” Preferred: “At your recent 86% completion rate, there is a 35% estimated chance of extending this streak through the next 7 eligible days.”

### Potential risks

Risk flags require a change in leading indicators, such as:

- Adherence below the trailing baseline.
- Rising unlogged rate.
- Repeated difficulty on a weekday.
- A strong negative predictor recently present.

Risk wording is conditional:

“Reading is at risk of missing its weekly target: 1 of 3 sessions is complete with 2 eligible days remaining; your 12-week completion rate from this position is 58%.”

## 22.3 Model selection and backtesting

For each prediction family:

1. Define eligible candidate models.
2. Use rolling-origin backtesting on the user’s history.
3. Score calibration and absolute error.
4. Select the simplest model within a small tolerance of the best score.
5. Record model version, training interval, features, and error.

Do not fit individualized models with fewer than:

- 20 eligible occurrences for a basic pace estimate.
- 60 occurrences for weekday-aware models.
- 180 days for seasonality.

## 22.4 Freshness

- Immediate lightweight estimates update after logging.
- Full model recalculation is debounced and runs in the background.
- Prediction cards show “Updated just now,” “Recalculating,” or “Stale due to unresolved data.”
- History edits invalidate predictions at and after the effective date.

## 22.5 Explainability

Every prediction discloses:

- Target being forecast.
- Current value.
- Recent pace or completion rate.
- Training interval and sample size.
- Assumptions.
- Point estimate and uncertainty interval.
- Backtest quality when available.
- Factors raising or lowering the estimate.

---

# 23. Timeline System

## 23.1 Temporal model

Forge distinguishes:

- **Effective time:** when behavior occurred or a schedule applied.
- **Recorded time:** when data was entered or edited.
- **Generated time:** when an analysis snapshot was produced.

This bitemporal distinction is essential because history can be edited forever.

## 23.2 Historical calculation modes

**Recalculated as-of cutoff:** includes the latest known revisions whose effective date is on or before the cutoff, using the current analytics model. This answers, “What does my history through then look like now?”

**Original snapshot:** includes only data recorded by the snapshot’s generated time and uses the model version then active. This answers, “What did Forge say then?”

The dashboard defaults to recalculated as-of because it is consistent with corrected history. Historical predictions and DNA offer an Original/Recalculated toggle when an original snapshot exists.

## 23.3 Global behavior

When the cutoff is not today:

- All logging controls are disabled.
- Header and window edge display historical mode.
- Queries include the cutoff.
- “Today” language changes to the selected period.
- Nearest milestones and theme projections use only data through the cutoff.
- Reward ownership is shown as of the cutoff in historical reward views; current ownership remains accessible.
- Settings and data-management screens remain current.

## 23.4 Granularity

- Year level: annual KPIs and full-year heatmap.
- Month level: monthly dashboard, weeks, milestones, and report.
- Day selection: inspect entries and evidence without changing the main analytical interval.

The slider is discrete by month to prevent meaningless continuous dates. Direct date entry and keyboard navigation are available.

## 23.5 Performance

- Precompute monthly summary manifests.
- Cache heatmap tiles by year and revision.
- Debounce full recalculation until 150 ms after scrub stop.
- Cancel obsolete query work when the cutoff changes again.
- Keep the timeline responsive while correlation/DNA details load progressively.

## 23.6 Comparison

Comparison supports:

- Selected period versus immediately previous equivalent period.
- Same period last year.
- Any two pinned months/years after 1.0.

Charts use aligned axes and explicitly label unequal eligibility or schedule changes.

---

# 24. Desktop Integrations

## 24.1 Windows notifications

Notifications are delivered through the Tauri notification capability and Windows notification system.

Types:

- Habit reminder.
- End-of-day unresolved reminder.
- Weekly/monthly report ready.
- Milestone/theme unlock.
- Stretch, eye-rest, hydration, and long-session reminder.
- Sync/security issue after cloud launch.

Each type has separate enablement. Notification content can hide habit names on the lock screen.

## 24.2 System tray

Tray menu:

- Open Forge.
- Quick Log.
- Today completion summary.
- Start/stop focus session if enabled.
- Snooze reminders.
- Quiet until tomorrow.
- Exit.

Closing the main window minimizes to tray only if the user chose that behavior. Otherwise it exits normally.

## 24.3 Focus session detection

Detection may use:

- Foreground application category, stored locally.
- Keyboard/mouse activity timestamps without content.
- User-started timer.
- Windows focus/full-screen state.

It must not use:

- Keystroke content.
- Window/document titles by default.
- Screen capture.
- File contents.
- Browser URLs/history.

App executables may be classified locally as development, writing, design, communication, or other. Users can review and override categories. Raw foreground transitions should be retained for no more than 24 hours by default, then aggregated into focus sessions.

## 24.4 Long coding/work sessions

The user chooses which application categories count as focused work and defines:

- Session threshold, default 50 minutes.
- Reminder type.
- Minimum reminder spacing, default 20 minutes.
- Snooze duration.
- Work hours.
- Full-screen behavior.

No habit is auto-completed from focus detection in MVP. A future automation may propose progress but must require user confirmation.

## 24.5 Stretch and eye-rest

- Stretch defaults: optional reminder after 50 continuous active minutes.
- Eye rest: optional 20-20-20 reminder.
- Idle time resets or pauses counters.
- Reminders coalesce when they would arrive together.
- User response options: Done, Snooze, Skip today.
- These responses are not habit progress unless the user explicitly links and confirms them.

## 24.6 Global shortcut and quick window

The default shortcut must be checked for conflicts and configurable. Registration failure displays a recoverable settings warning. The quick window follows the active monitor, respects Windows scaling, and does not steal focus during full-screen use unless explicitly invoked.

## 24.7 Updates

Application updates must be signed. Automatic background download may be offered, but installation requires user awareness and must never interrupt an active log or database migration. Release notes disclose analytics rule changes and migration implications.

---

# 25. Manager System

## 25.1 Scope

Managers are post-MVP account users who can observe explicitly shared data and, with separate explicit consent, lock history editing. A manager is not an administrator of the user’s Forge account.

## 25.2 Permission model

Permissions are deny-by-default and grant-based:

- View selected habit definitions.
- View selected habit progress.
- View selected statistics.
- View occurrence notes (off by default).
- View category/global summaries (off unless scope supports them).
- Lock history in authorized scope (separate consent).

Managers can never:

- Create, edit, archive, or delete the user’s habits.
- Add, remove, or correct progress.
- Complete or excuse occurrences.
- Change schedules, targets, categories, rewards, settings, or account data.
- Share onward.

## 25.3 Invitation and consent

1. Owner selects manager account.
2. Owner chooses habits and visible fields.
3. Manager accepts view relationship.
4. If desired, owner initiates a separate lock-consent flow.
5. Consent explains exact scope, lock policy, revocation behavior, and audit visibility.
6. Owner reconfirms with account authentication.

No prechecked lock permission.

## 25.4 Lock policies

Supported post-1.0 policies:

- Lock a specific closed date range.
- Lock history older than a rolling grace period, such as 7 days.
- Lock selected habits only.

A manager cannot lock today or future entries and cannot exceed consent. The owner may revoke consent at any time; revocation releases active locks immediately after sync and records an audit event. This preserves user ownership. If a stronger irrevocable accountability model is later desired, it requires explicit legal/product review and a new consent type.

## 25.5 Offline behavior

Because a device may be offline:

- The client retains the last verified active lock state.
- Owner edits within a locally known lock are blocked.
- Newly created remote locks cannot retroactively invalidate already committed offline edits without review.
- On sync, overlapping offline edits become a manager-lock conflict. The owner and manager see the audit; owner data is preserved, but shared reports label it “entered while device was offline before lock was received.”

## 25.6 Audit

The owner can view:

- What each manager can access.
- Every view/share/lock scope change.
- Lock date ranges.
- Consent version and time.
- Device/account that performed the action.
- Revocation and conflict history.

Manager statistic views should also be logged at a coarse level without recording every chart hover.

---

# 26. Offline Synchronization

## 26.1 Local-first model

The local SQLite database accepts commands immediately. Each canonical mutation writes a sync operation in the same transaction. The cloud server is a replication and coordination service, not a requirement for ordinary app use.

## 26.2 Operation envelope

Each operation contains:

- Globally unique operation identifier.
- Workspace, device, and actor.
- Entity and field/command scope.
- Base entity version.
- Hybrid logical timestamp.
- Effective time and recorded time.
- Schema version.
- Encrypted payload or payload reference.
- Integrity hash.

The server assigns a monotonic workspace sequence and stores operations idempotently.

## 26.3 Sync cycle

1. Detect connectivity without blocking the UI.
2. Push unsent operations in bounded batches.
3. Server validates authentication, authorization, schema, idempotency, and lock constraints.
4. Pull operations after the local cursor.
5. Apply compatible operations transactionally.
6. Detect conflicts and build derived invalidation ranges.
7. Advance cursor only after durable apply.
8. Rebuild affected projections in the background.

Backoff uses jitter. Manual “Sync now” never bypasses safety or rate limits.

## 26.4 Conflict policy

| Data | Default resolution |
|---|---|
| Additive measurable progress events | Preserve and sum distinct event IDs. |
| Same event edited on two devices | Keep both revisions; require resolution if totals differ. |
| Binary status changed on two devices | Latest hybrid logical write if one is a direct successor; otherwise user conflict. |
| Habit name/description | Per-field latest write; preserve losing value in conflict history. |
| Private notes | Attempt line-aware merge; otherwise user conflict. |
| Schedule/target revisions | Never blind-merge overlapping effective ranges; user conflict. |
| Reorder operations | Deterministic fractional ordering merge. |
| Delete versus edit | Tombstone wins for visibility; preserve edit and offer restore with changes. |
| Reward award | Set union by unique definition/evidence; deduplicate. |
| Manager lock versus offline edit | Preserve edit, flag policy conflict, follow Section 25.5. |

“Last write wins” must not be applied to every record. It is acceptable only for low-risk scalar preferences or causally ordered edits.

## 26.5 Clock and identity

Hybrid logical clocks provide deterministic ordering despite clock skew. Server time is advisory. Effective habit dates remain user-local semantics. Device identifiers are revocable and private keys are stored using Windows secure storage.

## 26.6 Encryption

- TLS for transport.
- Server-side encryption at rest is mandatory.
- End-to-end encryption is recommended for habit data and notes, using per-workspace data keys wrapped to authorized devices/accounts.
- Sharing requires explicit key grants to the manager.
- Search and analytics remain local when end-to-end encryption is active.
- Recovery-key UX must be designed before promising that the service cannot decrypt user data.

## 26.7 Schema evolution

Clients advertise supported sync schema versions. The server retains backward-compatible envelopes for a defined window. Incompatible new operations are held until upgrade rather than discarded. Migrations must be deterministic and idempotent.

---

# 27. Security Considerations

## 27.1 Threats

- Local database theft.
- Malicious or compromised manager account.
- Sync token theft.
- Tauri command injection from compromised webview content.
- Unsafe import archives.
- Tampered updates.
- Sensitive notification content.
- Excessive Windows activity monitoring.
- SQL injection and malformed migrations.
- Plugin or future AI exfiltration.

## 27.2 Controls

- Apply least-privilege Tauri capabilities; expose only required commands.
- No remote content in privileged app views.
- Strict content security policy with no arbitrary script execution.
- Validate every Tauri command at the Rust boundary.
- Parameterize all database queries.
- Sign releases and verify updates.
- Store authentication tokens and device keys in Windows Credential Manager/DPAPI-backed secure storage.
- Redact notes, habit names, account tokens, and paths from logs by default.
- Encrypt exports optionally with a user passphrase.
- Validate archive type, size, schema, paths, and checksums; prevent path traversal.
- Rate-limit authentication, invitations, and manager access.
- Require recent authentication for granting manager lock consent, exporting cloud data, or revoking devices.
- Provide device/session revocation.
- Maintain append-only access and consent audit logs.

## 27.3 Local database encryption

SQLite encryption is desirable but not automatically provided by SQLite or Prisma. Options such as SQLCipher introduce licensing, packaging, and migration considerations. MVP shall:

- Rely on Windows device encryption where available.
- Keep secrets outside the database.
- Offer clear privacy guidance.
- Design repository interfaces so SQLCipher or equivalent can be adopted.

Database-at-rest encryption is a 1.0 security decision and must not be claimed until implemented and independently tested.

## 27.4 AI boundary

Future AI features:

- Must be opt-in per feature.
- Must disclose what data leaves the device.
- Must minimize and redact payloads.
- Must not replace deterministic statistics with invented claims.
- Must cite the same evidence objects used by Forge Insights.
- Must not receive manager-visible private notes unless separately authorized.
- Must provide a fully local/non-AI fallback for reports.

---

# 28. Performance Considerations

## 28.1 Database

- Use write-ahead logging and short transactions.
- Keep canonical event writes append-oriented.
- Batch aggregate rebuilds.
- Use covering indexes for occurrence/date queries.
- Avoid materializing unlimited future occurrences; generate a bounded horizon and deterministic historical gaps.
- Periodically analyze database statistics and checkpoint WAL safely.
- Vacuum only under controlled maintenance conditions with progress/cancellation.

## 28.2 Analytics

- Partition invalidation by habit and date range.
- Cache daily and monthly aggregates.
- Use worker/background Rust tasks for CPU-heavy calculations.
- Bound correlation candidate pairs to active/selected habits and data-qualified pairs.
- Cancel obsolete timeline/report jobs.
- Persist job cursors for recovery.

## 28.3 Frontend

- Virtualize long habit/history tables.
- Render heatmaps with a technique validated for thousands of cells.
- Lazy-load analytics routes and prestige animation assets.
- Avoid rerendering the full dashboard on one numeric input.
- Use stable view models and memoized chart transformations.
- Pause motion offscreen or when the window is hidden.

## 28.4 Budgets

- Initial compressed frontend bundle target: under 1.5 MB excluding fonts and optional animation assets.
- Base memory target: under 180 MB after dashboard settles.
- Idle CPU: below 1% average without active animation/sync.
- Dynamic theme background: below 3% average GPU on reference hardware.
- Database growth target: under 250 MB for 10 years/100 habits excluding user attachments, which are not in MVP.

---

# 29. Accessibility

Forge targets WCAG 2.2 AA for its webview UI and Windows platform conventions.

## 29.1 Keyboard

- Every action is reachable without a pointer.
- Visible focus is never removed.
- Focus order follows visual order.
- Roving tabindex is used for grids/heatmaps where appropriate.
- Drag customization has move-up/down and resize alternatives.
- Escape and focus restoration work consistently.

## 29.2 Screen readers

- Semantic headings, landmarks, lists, tables, buttons, and dialogs.
- Habit controls announce name, type, target, current value, state, and shortcut.
- Heatmap cells announce date, eligibility, progress, and lock state.
- Charts include summaries and accessible data tables.
- Live regions announce successful logs and errors without excessive verbosity.
- Historical mode is announced on entry and route change.

## 29.3 Visual

- Normal text contrast at least 4.5:1; large text at least 3:1.
- UI component/focus contrast at least 3:1.
- 200% text zoom without loss of function.
- Color is never the sole status encoding.
- Color-blind-safe palettes and optional patterns.
- Windows high-contrast/forced-colors support.
- Minimum pointer target 24×24 pixels; primary logging targets should be at least 36×36.

## 29.4 Motion

- Honor `prefers-reduced-motion` and explicit in-app override.
- Reduced mode removes ambient motion, parallax, cursor trails, and large transforms.
- Essential state transitions use opacity or instant changes.
- No flashing above safe thresholds.

## 29.5 Cognitive accessibility

- Plain-language metric definitions.
- Consistent control placement.
- Progressive disclosure for advanced statistics.
- Undo for logging.
- Destructive confirmations state consequences.
- Dates and units are explicit.
- Celebrations can be dismissed and disabled.

## 29.6 Accessibility testing

Release gates include:

- Automated semantic/contrast checks.
- Keyboard-only route coverage.
- Narrator and NVDA smoke tests.
- 200% scaling and Windows high-contrast tests.
- Reduced-motion inspection.
- Heatmap/chart table equivalence tests.

---

# 30. Future Roadmap

## Foundation after MVP

- Google authentication.
- Encrypted cloud synchronization.
- Multiple Windows devices.
- Device management and recovery.
- Manager sharing and lock consent.
- Report PDF export and scheduled reports.

## Desktop expansion

- Detached analytics window.
- Windows widgets where platform support is stable.
- Calendar overlays and optional work-session integrations.
- Local automation rules requiring confirmation.
- Importers for common habit trackers.

## Intelligence

- Improved confounder-aware correlations.
- Change-point and seasonal analysis.
- Optional local AI explanation layer.
- Evidence-grounded coaching questions.
- User-defined analytic notebooks/views.
- Natural-language query that compiles to deterministic metrics.

## Platform

- macOS after Windows 1.0 quality is established.
- Linux based on demand and desktop-integration feasibility.
- A companion mobile capture client only if it remains subordinate to the desktop-first product; it must not drive desktop UX compromises.

---

# 31. MVP Scope

The MVP is a polished, fully local Windows application.

## Included

- Local profile with no account.
- Habit/anti-habit CRUD, archive, and restore.
- Binary and measurable tracking.
- Five supported schedule types.
- Categories.
- One parent plus nested sub-habits up to depth three.
- Current dashboard and quick logging.
- Full history editing.
- Current/longest streak, consistency, perfect periods, and lifetime statistics.
- Heatmaps and core habit/category/global analytics.
- Weekly/monthly local reports with deterministic Forge Insights.
- Initial same-day and next-day correlation engine.
- Initial Forge DNA after data thresholds are met.
- Milestone and completion-rate predictions.
- Timeline for month/year historical dashboards.
- Forge Level, built-in milestones, reward ownership, and all 48 packaged theme definitions.
- At least 12 themes immediately available; remaining theme requirements may be enabled as milestone definitions are validated.
- Keyboard navigation, command palette, accessible charts/tables.
- Windows notifications, tray, global quick log, optional focus/work/stretch/eye-rest reminders.
- Automatic local backups, full data export, restore, and diagnostics.

## Excluded

- Account authentication.
- Cloud sync and multiple devices.
- Managers and sharing.
- Purchases.
- AI-generated text.
- Mobile application.
- Public profiles/social feeds.
- Arbitrary schedule rule builder.
- Attachments.
- Team workspaces.

## MVP exit criteria

- All normative habit/schedule/anti-habit rules pass golden tests.
- No known data-loss defects.
- Migration and backup/restore drills pass.
- Accessibility release gates pass.
- Performance targets pass on reference hardware.
- Insight/correlation/prediction evidence can be reproduced from fixtures.
- At least four weeks of dogfooding and one external beta cycle complete.

---

# 32. Version 1.0 Scope

Version 1.0 should include the MVP plus:

- Production Google authentication.
- Encrypted cloud synchronization.
- Multi-device management.
- Manager view sharing and revocable lock consent.
- Sync conflict center.
- Report PDF/CSV export.
- Importers for at least two common formats.
- Full 48-theme reward mapping and prestige ceremonies.
- Dashboard layout rewards and badge profiles.
- Original versus recalculated historical DNA/predictions.
- Confounder-adjusted correlation models.
- Prediction backtesting quality display.
- ARM64 Windows packaging if supported.
- At-rest database encryption decision implemented or explicitly declined with documented rationale.
- Signed automatic update channel and rollback/recovery strategy.

1.0 is not ready merely when features exist; sync correctness, permission security, migration safety, and analytics calibration are release blockers.

---

# 33. Post-1.0 Ideas

- Local-first shared household or small-team workspaces.
- Manager comments without progress-edit permission.
- User-defined calculated metrics.
- Configurable dashboard analytic widgets.
- Detached multi-monitor report boards.
- Optional calendar context import.
- Read-only public statistic snapshots with expiration.
- Privacy-preserving benchmark cohorts, only with explicit opt-in and sufficient anonymity.
- Evidence-grounded AI report conversation.
- On-device model for pattern summarization.
- Wearable/health data connectors with strict source labeling.
- Habit templates and shareable template files.
- Automation API with scoped tokens.
- Plugin system with sandboxed, permissioned extensions.
- Local webhooks or command-line logging for desktop power users.
- Mobile companion for capture and notifications, not primary analytics.

---

# 34. Risks and Trade-offs

| Risk/trade-off | Impact | Mitigation/decision |
|---|---|---|
| Prisma does not naturally run inside a Tauri webview | Runtime architecture confusion and sidecar complexity | Use Prisma schema/migrations at build time and Rust SQLite access at runtime; record ADR. |
| “Everyone” is too broad a targeting statement | Incoherent onboarding and defaults | Design for universal basics, then support the defined modes/personas through progressive disclosure. |
| Deep analytics can overwhelm casual users | Reduced usability | Keep Today simple; place confidence/formulas behind expandable evidence. |
| Correlation may be misread as causation | Harmful conclusions | Strong language rules, thresholds, confidence, absolute effects, and disclaimers. |
| Anti-habit missing data can be mistaken for failure or success | Biased analytics | Store explicit success, explicit occurrence, and unknown separately; show logging coverage. |
| Editable history changes achievements | Confusing reward ownership | Recalculate statistics but keep legitimately awarded rewards permanent; retain evidence snapshot. |
| Parent habits can double-count global completion | Inflated metrics and levels | Exclude derived parents from additive totals and base level points. |
| Schedule changes can rewrite meaning | Broken streak and fairness disputes | Effective-dated revisions with an explicit retroactive option. |
| “Perfect” periods can encourage guilt | Product philosophy conflict | Celebrate without punishment; show strong partial periods; no streak-loss manipulation. |
| Desktop focus detection feels invasive | Trust loss | Opt-in, local processing, minimal signals, retention limits, visible controls. |
| Offline manager locks are not immediately knowable | Policy conflicts | Preserve offline edits, flag and audit; do not silently erase user data. |
| End-to-end encryption complicates sharing/recovery | Account lockout and implementation cost | Design key model before promise; staged security review. |
| 48 themes increase QA and asset cost | Contrast/performance regressions | Declarative manifests, automated validator, static fallbacks, tiered release validation. |
| Timeline across all analytics is expensive | Scrub latency | Monthly precomputation, cancellation, staged detail loading. |
| Predictions can appear overconfident | Misleading expectations | Intervals, backtesting, data thresholds, and “no reliable estimate.” |
| Level system can reward habit quantity | Gaming and unhealthy behavior | Daily base cap, parent exclusion, milestone weighting, no spendable currency. |
| Historical snapshots increase storage | Database growth | Store compact evidence/manifests; retention policy for superseded non-award snapshots. |
| Tauri/Windows APIs evolve | Maintenance burden | Adapter boundaries, capabilities audit, supported OS policy. |

---

# 35. Coding Standards

These standards govern the future implementation; this SDS does not contain source code.

## 35.1 TypeScript and React

- Strict TypeScript with no unchecked implicit types.
- Validate all external/Tauri payloads at boundaries.
- Prefer named domain types over primitive strings/numbers.
- React components remain small, semantic, and testable.
- Do not place canonical calculations in hooks or presentation components.
- Avoid effect-driven derived state when it can be computed declaratively.
- Provide error, loading, empty, stale, and historical states for every data view.
- Feature public interfaces control cross-feature imports.

## 35.2 Rust

- Domain errors are typed and mapped to stable frontend error codes.
- Avoid panics in user-controlled paths.
- Database operations are parameterized and transactional.
- Blocking database/CPU work does not run on the UI thread.
- Platform-specific code remains behind interfaces.
- Unsafe Rust requires a documented justification and review.

## 35.3 Database

- Migrations are immutable after release.
- Every migration includes forward test, representative large-data test, and recovery plan.
- Constraints enforce domain invariants where practical.
- Soft deletion/tombstones are mandatory for synchronizable entities.
- Derived tables identify calculation and source revisions.
- Date/time fields state whether they are UTC instant, local date, or period key.

## 35.4 Analytics

- Formula definitions are versioned.
- Golden fixtures include boundary dates, timezone changes, schedules, anti-habit unknowns, parent habits, and history revisions.
- Randomized methods use recorded seeds where reproducibility matters.
- Numerical tolerances are explicit.
- A user-facing claim cannot be added without evidence schema and eligibility tests.

## 35.5 Testing

Required layers:

- Domain unit tests.
- Property-based tests for schedules, streaks, sync merge, and level ledger idempotency.
- Repository integration tests against SQLite.
- Migration tests from every supported prior version.
- Frontend component and accessibility tests.
- End-to-end critical journeys.
- Visual regression tests for all themes and density modes.
- Analytics golden tests.
- Sync partition, delay, duplication, and clock-skew scenarios.

## 35.6 Documentation

- Public modules and domain rules include rationale.
- ADRs record architecture choices.
- Data dictionary documents every canonical and derived field.
- User-visible metrics have plain-language definitions.
- Release notes identify behavior/calculation changes.

---

# 36. Project Conventions

## 36.1 Naming

- Product UI uses sentence case.
- “Anti-habit” is hyphenated.
- “Forge Level,” “Forge Insights,” and “Forge DNA” retain capitalization.
- Database tables/entities use singular conceptual names in documentation; implementation naming must be consistent.
- Boolean names express positive truth, such as `isArchived`, not ambiguous negations.
- Times end in “At/Time”; local calendar values end in “Date”; period identifiers end in “Key.”

## 36.2 Identifiers and versions

- UUIDv7-compatible stable identifiers generated offline.
- Separate schema version, sync protocol version, analytics model version, insight-template version, milestone-rule version, and theme-manifest version.
- User-facing errors include a stable support code, not a stack trace.

## 36.3 Dates and time

- Store instants in UTC.
- Store IANA timezone identifiers.
- Never derive historical local dates using only the current timezone.
- Week-start is a user/workspace preference captured in schedule revisions.
- Date ranges are defined as half-open internally and shown inclusively in UI.

## 36.4 Units

- Units have symbol, display name, decimal precision, and optional dimension.
- Conversions occur only within a compatible dimension and with an explicit factor.
- User-entered values retain intended precision.
- Locale-aware input/output must not change canonical values.

## 36.5 User-visible terminology

- Use “complete,” “success,” “occurred,” “unlogged,” and “excused.”
- Avoid “failed” as a headline; it may appear in technical metric definitions when necessary.
- Use “estimate” and “likely range” for predictions.
- Use “association” before “cause.”
- Use “recalculated” when history/model changes.

## 36.6 Error handling

- Explain what happened, what data is safe, and what the user can do.
- Preserve entered values after recoverable errors.
- Background job errors do not block logging.
- Database integrity errors stop writes, create a diagnostic snapshot, and guide restore/recovery.
- Sync errors distinguish offline, authentication, permission, conflict, and service failure.

## 36.7 Feature flags

Feature flags may stage unfinished capabilities but must not create multiple incompatible data semantics. Analytics rules, permissions, and migrations require explicit versioning rather than casual flags.

---

# 37. Recommended Development Phases

## Phase 0: Product and architecture validation

- Approve this SDS and open decisions.
- Record ADRs for runtime database access, state management, time semantics, and analytics versioning.
- Prototype schedule generation, Tauri/SQLite throughput, heatmap rendering, and Windows notification/focus APIs.
- Define reference hardware and representative data fixtures.
- Validate theme token contrast rules.

**Exit:** risky technical assumptions are measured; canonical domain rules are testable.

## Phase 1: Domain and persistence foundation

- Profile, workspace, category, habit, schedule, target, occurrence, and progress models.
- Migration runner, backup-before-migrate, repositories, and command/query boundary.
- Deterministic schedule, completion, anti-habit, parent, and history-edit rules.
- Core test fixtures and data dictionary.

**Exit:** headless domain tests cover all schedule and progress semantics.

## Phase 2: Daily experience

- Application shell, routing, theme tokens, Today dashboard.
- Habit/category editors.
- Binary, anti-habit, and measurable logging.
- History editor, archive/restore, quick undo.
- Keyboard model and command palette.

**Exit:** a user can manage and log habits quickly with keyboard or pointer.

## Phase 3: Core analytics

- Aggregation jobs, streaks, consistency, perfect periods, lifetime statistics.
- Heatmaps, habit/category/global analytics.
- Weekly/monthly reports and evidence-backed template insights.
- Data-quality states and accessible chart tables.

**Exit:** all metrics reproduce golden fixture results and explain their inputs.

## Phase 4: Motivation and personalization

- Milestone registry and awards.
- Forge Level ledger and curve.
- Reward ownership and gallery.
- Theme manifests, 12 starter themes, then the remaining validated themes.
- Dashboard layouts, badges, backgrounds, cursor effects.

**Exit:** rewards are idempotent, accessible, and resistant to duplicate logging.

## Phase 5: Advanced intelligence

- Correlation engine.
- Forge DNA.
- Prediction engine and backtesting.
- Evidence inspector.
- Historical snapshot generation.

**Exit:** no headline claim appears below eligibility thresholds; forecasts expose uncertainty.

## Phase 6: Timeline and desktop polish

- Global timeline and historical dashboard.
- Original versus recalculated snapshots where available.
- Tray, global quick log, Windows notifications.
- Optional focus/work/stretch/eye-rest integration.
- Motion, reduced-motion, high contrast, multi-scale testing.

**Exit:** desktop integrations pass privacy and accessibility review; timeline meets latency budgets.

## Phase 7: MVP hardening

- Import/export/restore.
- Migration drills and corrupted-database recovery.
- Performance profiling at scalability targets.
- Accessibility audit.
- Dogfood and external beta.
- Signed installer and update validation.

**Exit:** MVP exit criteria in Section 31 are satisfied.

## Phase 8: Account and synchronization

- Authentication, device keys, account linking.
- Operation log, sync service, cursors, conflicts, encryption, device management.
- Adversarial network tests and recovery.

**Exit:** no data loss across partitions, duplication, reordering, clock skew, or migration scenarios.

## Phase 9: Managers and 1.0

- Share grants, field scopes, consent, locks, audit, offline lock conflict handling.
- Manager read-only surfaces.
- Export/report improvements, full reward mapping, ARM64 evaluation.
- Security review and 1.0 release hardening.

**Exit:** all 1.0 scope and security requirements pass.

---

# Appendix A. Detailed Domain Rules

## A.1 Occurrence resolution precedence

For one occurrence:

1. A valid active excusal resolves it as excused.
2. Otherwise, active progress events are reduced in recorded causal order.
3. A direct total correction supersedes earlier total state but does not delete the audit trail.
4. Later additive events add to the corrected total.
5. Binary status uses the latest causally valid explicit state.
6. Unknown means no active explicit resolution.
7. A manager lock affects edit permission, not the resolution formula.

## A.2 Anti-habit semantics

- Success means the user explicitly states the undesired action did not occur during the due window.
- Occurred means the user explicitly states it did occur.
- Unknown means the user has not resolved the occurrence.
- Forge never converts Unknown to Success.
- Default completion statistics treat Unknown as not completed after window close, while logging coverage reveals uncertainty.
- Correlations about undesired behavior exclude Unknown from both occurred/not-occurred groups.
- UI wording is supportive and factual; no red punishment animation.

## A.3 Parent habits

- A child may have only one parent.
- A parent with children is derived for periods where at least one child is eligible.
- Parent success requires every eligible child success.
- Excused children are excluded. If all children are excused/not scheduled, parent is not eligible.
- A child schedule may differ from the parent; the parent’s selected window gathers child obligations ending within it.
- Parent progress appears in navigation and summaries but is excluded from additive global totals, level base points, and global completion milestones.
- Removing the last child returns the parent to an independently loggable habit only after explicit user confirmation of tracking mode/target.

## A.4 History edits

- Editing is allowed indefinitely by default.
- Edits are append-oriented revisions, not silent row replacement.
- The user may see who/what changed an entry and when.
- Recalculation begins at the earliest affected effective date, bounded by metrics that need earlier context.
- A past success removal may change streaks and current statistics but does not automatically remove a legitimately awarded cosmetic reward.

## A.5 Deletion

- Archive is the recommended reversible action.
- Delete tombstones synchronizable canonical entities.
- Derived caches may be physically deleted and rebuilt.
- Deleting a habit does not erase milestone/reward audit evidence unless the user performs a separate full privacy purge.
- Full account/data deletion after cloud launch follows a defined retention and legal policy.

---

# Appendix B. Analytics Formula Reference

| Metric | Definition |
|---|---|
| Occurrence success | Binary explicit success or measurable total at least target. |
| Completion percentage | Successful equivalent required units / eligible required units, capped per occurrence. |
| Logging coverage | Explicitly resolved, non-excused closed occurrences / eligible closed occurrences. |
| Consistency | Completion percentage over selected interval; default dashboard uses trailing 90 eligible days or 12 weeks according to schedule. |
| Current streak | Consecutive eligible successful occurrences ending at the most recently closed occurrence, extended provisionally by current success. |
| Longest streak | Maximum historical run of eligible successful occurrences. |
| Perfect day/week/month | All eligible obligations ending in the period succeeded and logging coverage is 100%. |
| Relative improvement | `(current − baseline) / |baseline|`, shown only when baseline is meaningfully nonzero. |
| Percentage-point change | `current percentage − baseline percentage`. |
| Relative lift | `(P(outcome|predictor) − P(outcome|not predictor)) / P(outcome|not predictor)`. |
| Milestone ETA | Remaining amount / robust recent eligible pace, mapped to future schedule windows. |
| Prediction interval | Range expected to contain future outcome at stated probability under model assumptions. |

All displayed percentages must identify whether they are relative percentages or percentage-point differences.

---

# Appendix C. Acceptance Scenarios

1. **Anti-habit silence:** “Did not smoke” has no log yesterday. Yesterday is unlogged, not success. Completion is not credited; correlations do not infer smoking occurred.
2. **Anti-habit explicit occurrence:** User selects “Occurred.” Completion is unsuccessful, logging coverage is complete, and the date becomes eligible for undesired-action correlations.
3. **Measurable target:** Water target is 8 glasses. Entries of 3 and 5 resolve success. A later 2-glass entry produces 10 total but still 100% occurrence adherence; lifetime total includes 10.
4. **X times per week:** Gym is 3/week. Monday, Wednesday, and Friday successes complete the week. Two successes leave it incomplete when the week closes.
5. **Open weekly window:** Gym has 2 of 3 on Thursday. The current weekly streak is “on track,” not broken.
6. **Schedule edit:** Reading changes from daily to weekdays effective next Monday. Earlier weekends remain eligible; later weekends do not.
7. **Parent completion:** Morning Routine has three eligible children. Two succeed and one remains unlogged; the parent is incomplete. When the third succeeds, the parent derives success without extra global credit.
8. **Excusal:** A travel-day occurrence is excused. It does not count in consistency and neither extends nor breaks the streak.
9. **History correction:** Removing a success 200 days ago changes affected streak and analytics. An already earned theme remains owned and its award retains original evidence.
10. **Manager lock:** A manager with view permission but no lock consent cannot create a lock. A manager with consent can lock only authorized closed ranges.
11. **Offline lock race:** User edits offline before receiving a newly created lock. Sync preserves the edit, creates an audited conflict, and does not silently discard it.
12. **Correlation wording:** Reading is 71% after Gym and 50% otherwise. Forge may say “42% more likely” only alongside 71%, 50%, +21 points, sample size, and confidence.
13. **Low sample:** A relationship has 12 paired dates. It does not appear as a headline insight or DNA statement.
14. **Timeline:** Selecting June 2024 changes heatmap, summary, level-as-of, milestones, DNA, and predictions. Logging is disabled and the app clearly shows historical mode.
15. **Prediction uncertainty:** Recent pace is zero. Forge shows “No reliable estimate,” not an infinite or fabricated milestone date.
16. **Perfect empty day:** No habits are scheduled. The day is “No obligations,” not perfect.
17. **Timezone travel:** A completed local-day occurrence retains its original effective local date after the user changes timezone.
18. **Sync duplication:** The same progress event arrives twice. Idempotent operation identifiers prevent double counting and duplicate level credit.

---

# Appendix D. Consistency Review and Open Decisions

## D.1 Consistency review

The specification has been reviewed against the product brief. The following potentially conflicting requirements have been resolved:

- **Offline-first versus future cloud:** local SQLite remains the immediate source of truth; sync replicates an operation log.
- **Editable history versus permanent rewards:** analytics recalculate, while legitimately granted cosmetic ownership remains permanent and auditable.
- **Anti-habit success versus missing logs:** success is explicit; missing remains unknown and earns no completion.
- **Parent completion versus global totals:** parent status is derived but excluded from additive totals and base level points.
- **Desktop assistance versus privacy:** all observation is opt-in, local, content-free, minimal, and retention-limited.
- **Historical predictions versus edited history:** Original and Recalculated historical modes are distinct.
- **Premium animation versus accessibility:** reduced-motion and high-contrast overrides always win.
- **Prisma versus Tauri:** Prisma defines/migrates the schema at build time; Rust owns runtime access unless a separate sidecar ADR changes the decision.
- **Healthy perfectionism versus perfect-period rewards:** perfection is celebrated but never protected through paid freezes, guilt, or loss-based mechanics.
- **Broad audience versus advanced analytics:** fast defaults and progressive disclosure serve casual users; evidence views serve advanced users.

No unresolved contradiction prevents MVP implementation under the decisions in this SDS.

## D.2 Decisions requiring product confirmation

These choices have defaults in this SDS so implementation can proceed, but product leadership should explicitly confirm them before the relevant phase:

1. **Runtime persistence:** confirm build-time Prisma plus Rust SQLx/rusqlite rather than a Node/Prisma sidecar.
2. **Parent depth:** confirm maximum three levels.
3. **Excused streak behavior:** confirm that excused occurrences bridge but do not extend or break streaks.
4. **Reward permanence:** confirm that earned cosmetics remain after ordinary history correction.
5. **Manager revocation:** confirm that owner revocation immediately releases locks, rather than supporting irrevocable lock periods.
6. **Database encryption:** choose SQLCipher/equivalent for 1.0 or explicitly rely on OS storage encryption.
7. **Week definition:** default to locale/user-selected week start rather than ISO Monday for every user.
8. **X-per-week same-day credit:** MVP allows one binary completion unit per day; multiple same-day sessions require a later explicit option.
9. **Imported history rewards:** confirm that validated imports may grant level and rewards without replaying all ceremonies.
10. **Prestige thresholds:** finalize exact mappings for the 12 prestige themes after cohort simulations; illustrative requirements in this SDS are not final balance values.
11. **Historical snapshot retention:** define how long superseded non-award report/prediction snapshots are retained.
12. **Telemetry:** decide whether 1.0 offers opt-in anonymous telemetry or remains entirely telemetry-free.

## D.3 Explicitly deferred design decisions

These are outside MVP and must not be invented during implementation:

- Cloud provider and server technology.
- Subscription or business model.
- End-to-end encryption recovery design.
- Public profile/sharing design.
- AI model/provider and on-device versus cloud execution.
- macOS/Linux support dates.
- Mobile companion scope.
- Health/wearable integrations.
- Plugin/automation security model.

---

# Approval

Once the decisions in Appendix D.2 are accepted or amended through ADRs, this SDS is sufficient to begin phased implementation without inventing major product behavior. Any future feature must preserve the core principles of explicit logging, local-first ownership, explainable evidence, accessible desktop-native interaction, and non-punitive motivation.
