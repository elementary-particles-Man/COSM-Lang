# 外部統合

## 責務境界表

| 機構 | 責務 | COSM-Lang側の境界 | 状態 |
|---|---|---|---|
| MLA | 独立外部機構（`MemLib2AI` / `memlib2ai-core`） | [P0-03-MLA-Audit-and-Boundary.md](./P0-03-MLA-Audit-and-Boundary.md) で現行監査済み（HEAD `900fa83`）。接続契約は P4 Draft | 監査済み・接続未承認 |
| BRG-ECO | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| PIG（`pageindex2gpt-core`） | 独立外部機構 | 固定リビジョン `fdaa073947584d38d7c50b887b6fccb1252facf8` を維持。機械的置換はしない | 固定維持 |
| Tagger（COSM-OS側） | COSM-OS側の正規化・属性識別 | COSM-Lang側には移管しない | 未承認・未実装 |
| COSM-PH | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| PHOTON | 実験資産のみ | `experiments/local-llm-photon-20261210/` のみ。正式統合はしない | 実験資産のみ |
| COSM-Relay | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| COSM-OS | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| COSM-DB | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| Strata | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |
| その他Harness・推論エンジン | 独立外部機構 | 接続設計は未実施 | 未承認・未実装 |

## 制約

- MLAとの責務照合・接続設計は後続正式設計工程で実施する。
- PIG依存は機械的に置換しない。
- 他PJの実装を無断で移管・複製・再実装しない。
