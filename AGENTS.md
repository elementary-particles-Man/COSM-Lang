# AGENTS.md (COSM-Lang / formerly THP-TCP)

後続エージェント向けの引き継ぎ・作業ルール。必要最低限だけ更新すること。

## Shared agentic operating principles
- 共通の開発原則は `agentic-operating-principles` skill を参照する。
- planning / routing / tool use / recovery / guardrails / evaluation / resource awareness の一般論は skill 側に寄せる。
- この `AGENTS.md` には repo 固有の path、禁止事項、検証コマンドだけを残す。

## 1) 応答言語
- 以後のやり取りは **日本語** を優先。

## 2) 仕様の前提（合意済み）
- Bootstrap: `HELLO / DICT_SNAPSHOT / DICT_ACK`
- `max_datagram` 交渉（メッセージ無制限 / datagram上限あり）
- Fragmentation (CONT) + flags
  - `F_CONT=0x80`, `F_LAST=0x40`
  - fragment header: `[msg_id:16][part_no:u8][part_total:u8][orig_token:u8][frag_bytes...]`
- AES‑256‑GCM nonce+tag 明示 on‑wire
- CBOR deterministic（canonical）必須
- CONT（輸送）と UPDATE（辞書更新）の意味論分離
- DICT_SNAPSHOTは再構成後のみ処理、欠片はERROR

Phase0 (v1.0.2) フレーム：
`[TOKEN:u8][FLAGS:u8][LEN:u16be][PAYLOAD:LEN]`

## 3) 参照先（まずここを見る）
- `README.md`
- `docs/spec/THP-TCP-v1.0.1-Addendum.md`
- `docs/spec/THP-TCP-v1.0.2-Addendum.md`
- `docs/spec/THP-TCP-AESGCM-KeyMgmt-v1.0.md`
- `docs/spec/THP-TCP-CBOR-FieldTables-v1.0.md`
- `docs/spec/THP-TCP-Nickname-Addressing-v1.0.md`
- `docs/spec/THP-TCP-AI-Guidance-v1.0.md`

機械可読テーブル:
- `docs/spec/tables/thp-tcp-fixed-tokens-v1.0.1.json`
- `docs/spec/tables/thp-tcp-cbor-fields-v1.0.json`
- `docs/spec/tables/thp-tcp-nickname-fields-v1.0.json`

## 4) ログ・背景
- `logs/flux-zen-talk-log.txt`
- `docs/devlogs/codex-handoff-ja.md`

## 5) リポジトリ整理方針
- 旧資産は `Olds/` に退避済み（基本触らない）
- `.codex_backups/` は追跡解除済み

## 6) 実装（Rust）方針
- COSM-LangP 本体: `src/cosm_langp/`（旧 `src/thp_tcp_translator/`）
- 互換 re-export クレート: `src/thp_tcp_translator/`（既存利用者・バイナリ名互換）
- 仕様変更を伴わない名称整理では wire 形式、Token 番号、暗号契約、辞書形式、意味定義を変更しない
- 監督役（実装は他エージェントに委譲、検証中心）

## 7) 次の推奨タスク
1) Rust translator の実装タスクをJSON化して委譲
2) 仕様統合（英/日）を生成
3) compliance tests の草案追加
