# COSM-Lang Roadmap R-to-P Mapping

- 文書名: `docs/roadmap/COSM-Lang-Roadmap-R-to-P-Mapping.md`
- 状態: Draft
- 位置付け: 既存実装ロードマップ `R0〜R9` と新総合開発ロードマップ `P0〜P∞` の対応マッピング案
- 注意: 本マッピングは Rev.0 Draft / Rev.1 Draft 承認前の整理案である。新 Phase の完了条件を既存 R 工程の PASS で代替しない。

## 対応表

| R ID | 内容 | 既存状態 | 対応する新 Phase | 対応理由・注記 |
|---|---|---|---|---|
| R0 | 名称・文書・責務整理 | 整理継続 | P0（P0-04 リポジトリ整理） | 文書・責務整理の継続作業として継承 |
| R1 | Phase0 / crypto / fragment reference | 成立 | P3（P3-04 既存 THP-TCP 成果の接続） | 基礎資産として継承 |
| R2 | semantic definitions + compact dictionary + Manifest v2 | 成立案 | P2 / P3 | 辞書・世代管理の基礎として継承 |
| R3 | PIG profile 0 common codec 接続 | 成立 | P3 / P4 | 外部機構接続の基礎。PIG 固定 rev を維持 |
| R4 | profile 1 PIG artifact pack | 未着手 | P7（物理表現・圧縮最適化）または P4（外部記憶契約） | 採否判定は P7 または P4 で実施 |
| R5 | J0 / C0 outer preflight | 文書のみ | P2（P2-05 接続互換）→ P3（実装） | 文書成果を P2 で接続互換確認し、P3 で実装 |
| R6 | READ / SYNC / repair 実接続 | 未成立 | P3 / P5 | 実 AI 間 E2E 接続基盤として継承 |
| R7 | TASK-A runtime 三体安定稼働 | 別案件 | P5（P5-01 実験環境構築） | 別案件管理を維持 |
| R8 | TASK-B model boundary | 別案件 | P5 / P6 | 自由会話・意味受理・`UPDATE=0/9` 切り分けとして継承。別案件管理を維持 |
| R9 | common SIMD / GPU kernel | 保留 | P7（P7-03 ハードウェア最適化） | 保留状態を維持し、P7 で再評価 |

## 制約

- 本マッピングは整理案であり、承認済みではない。
- 既存 R 工程の PASS は、新 Phase の完了条件を満たすものではない。
- 別案件として管理される R7 / R8 は、新 Phase への統合を意味しない。
