# COSM-Lang 設計文書 正本索引

## 概要

本ディレクトリは、COSM-Lang 総合基本設計書・総合詳細設計書の正本索引を管理する。

## 正本候補・既存文書一覧

| 分類 | 文書名 | パス | 状態 | 備考 |
|---|---|---|---|---|
| 正本候補 | COSM-Lang総合基本設計書 Rev.1.1 Draft（ADMIN作成） | 未配置 | **受領待ち・正本候補枠** | 基本設計の正本候補はこちら（Rev.1とは別管理） |
| 改訂差分資料 | COSM-Lang総合基本設計書 Rev.1 Draft（Glimmer作成） | `./COSM-Lang-Basic-Design-Rev1-Draft.md` | **保全・改訂差分資料（正本ではない）** | `eaa3f5b` / ADMIN Rev.1.1と混同禁止 |
| 正本候補 | COSM-Lang総合詳細設計書 Rev.0 Draft（ADMIN作成） | 未配置 | **受領待ち** | 配置後に統合ドラフトと正式照合 |
| 継承資料 | 統括04 開発継承バトン（2026-12-25） | 未配置 | **受領待ち** | PH/Relay/CLEAR分界の最終照合元 |
| 統合ドラフト | COSM-Lang 詳細設計統合ドラフト | `./COSM-Lang-Detailed-Design-Consolidation-Draft.md` | Draft（未承認・ADMIN原本受領待ち） | 11必須論点・5/6/9非固定整理 |
| 対照表 | P2 設計差分・矛盾・採否対照表 | `./COSM-Lang-P2-Diff-Conflict-Matrix.md` | Draft（未承認・ADMIN原本受領待ち） | 正本管理ルール・矛盾対照 |
| 正本候補 | COSM-Lang総合基本設計書 Rev.0 Draft | `./COSM-Lang-Basic-Design-Rev0-Draft.md` | **登録済み・承認前ドラフト** | `COSM-LANG-BD` / 2026-12-16 JST / 監査対象 |
| 正本候補 | COSM-Lang総合開発ロードマップ Rev.0 Draft | `./COSM-Lang 総合開発ロードマップ.md` | **登録済み・承認前ドラフト** | 2026-12-22 / P0〜P∞・監査対象 |
| 詳細設計ドラフト | P2-01 論理データ構造ドラフト | `./detailed/P2-01-Logical-Data-Model-Draft.md` | Draft（未承認・未実装） | WORD / ATTRIBUTE / 任意階層 |
| 詳細設計ドラフト | P2-02/03/04 辞書・制御・意味世代ドラフト | `./detailed/P2-02-03-04-Dict-Control-Generation-Draft.md` | Draft（未承認・未実装） | NS0〜NS2+ / 6論理制御 / HOT-WARM-COLD |
| 詳細設計ドラフト | P2-05/06/07 互換・MLA・参照表現ドラフト | `./detailed/P2-05-06-07-Compat-MLA-RefRepr-Draft.md` | Draft（未承認・未実装） | J0〜L0 / MLA契約 / 参照表現 |
| 仕様追補ドラフト | v1.0.3 適用境界整理提案 | `../spec-drafts/THP-TCP-v1.0.3-Freedom-Boundary-Proposal.md` | PROPOSED / Draft | 既存 `docs/spec/` 不変 |
| 外部監査 | P0-03 MLA現行実装監査・責務照合 | `../integration/P0-03-MLA-Audit-and-Boundary.md` | Draft（監査完了・接続未承認） | `MemLib2AI` HEAD `900fa83` |
| 研究台帳 | 研究課題・評価計画台帳 v1 | `../research/COSM-Lang-Research-Agenda-v1.md` | Draft | RS-01〜RS-10 |
| 既存整理文書 | COSM-Lang-Basic-Design-v1.md | `../cosm-lang/COSM-Lang-Basic-Design-v1.md` | 参考・整理v1 | 正本ではない |
| 既存整理文書 | COSM-LangP-Detailed-Design-v1.md | `../cosm-lang/COSM-LangP-Detailed-Design-v1.md` | COSM-LangP詳細設計整理v1 | 正本ではない |
| 既存整理文書 | COSM-Lang-Implementation-Status-v1.md | `../cosm-lang/COSM-Lang-Implementation-Status-v1.md` | 現行実装状態管理書 | 正本ではない |
| 既存整理文書 | COSM-Lang-Spec-Index-v1.md | `../cosm-lang/COSM-Lang-Spec-Index-v1.md` | 仕様索引 | 正本ではない |
| 既存整理文書 | COSM-Lang-Repository-Inventory-v1.md | `../cosm-lang/COSM-Lang-Repository-Inventory-v1.md` | 棚卸し | 正本ではない |
| 既存整理文書 | COSM-Lang-Responsibility-Boundaries-v1.md | `../cosm-lang/COSM-Lang-Responsibility-Boundaries-v1.md` | 責務境界 | 正本ではない |
| 既存整理文書 | COSM-Lang-ADMIN-Handoff-20261215.md | `../cosm-lang/COSM-Lang-ADMIN-Handoff-20261215.md` | 引継ぎ | 正本ではない |

## 注意書き

- 設計ドラフトを独断で正式承認済み仕様に変更しない。
- 未作成の詳細設計書を完成済みとして扱わない。
- ハッシュ拘束された既存 `docs/spec/` ファイルは移動・変更していない。
