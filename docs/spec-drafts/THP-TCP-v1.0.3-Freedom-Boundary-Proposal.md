# THP-TCP v1.0.3 Freedom Boundary Proposal

- 状態: `PROPOSED / DRAFT / NO-EXISTING-WIRE-CHANGE`
- 対象: `docs/spec/THP-TCP-v1.0.3-Addendum.md`
- 位置付け: 提案追補ドラフト（未承認・未実装）

## 1. 目的

既存のハッシュ拘束・Normative 文書 `docs/spec/THP-TCP-v1.0.3-Addendum.md` を1バイトも変更せず、`COSM-Lang` 総合基本設計書 Rev.0 Draft の「自由会話・無益な会話の自由・未知語許容」との適用境界を明確化する。

## 2. 現行 v1.0.3 の課題箇所

1. `LIVE_ACCEPTED` 到達前は contextual token / `LIVE_STATE_DELTA` 送信禁止（厳格な admission gate）
2. `domain_payload` はタスク要件時のみ非構造化テキストを許可

## 3. 二層適用境界

### 3.1 Strict Transport / Task Profile（旧 THP-TCP 互換）

- 既存 `v1.0.3` をそのまま適用する。
- `READ_REQUIRED -> SYNC_REQUIRED -> LIVE_ACCEPTED` の順序を維持する。
- 固定 Token / deterministic CBOR / Manifest v2 hash 拘束 / AES-256-GCM を変更しない。

### 3.2 COSM-Lang Open Discourse Profile（新規提案・未実装）

- 自由会話・雑談・仮説生成・未知語を含む対話向けの新規提案プロファイルとする。
- 通信層の暗号化・到達性と、言語層の未知語許容・意味解釈保留を分離する。
- 未知の `WORD` や未合意の方言を `ERROR` でセッション遮断せず、引用保持（`QUOTE_RAW` 相当）・暫定保留・定義取得要求を許容する。

## 4. 安全境界

- 発話内容の自由は制限しない。
- 外部機能実行権限・正本辞書更新権限は発話から自動発生させない。
- 意味を反転させ得る未知の制御構造は理解済みとして処理しない。

## 5. 非変更保証

以下を変更しない。

- `docs/spec/THP-TCP-v1.0.3-Addendum.md`
- `docs/spec/tables/`
- Manifest v2（15/15 PASS）
- wire形式
- Token番号
- 暗号契約
