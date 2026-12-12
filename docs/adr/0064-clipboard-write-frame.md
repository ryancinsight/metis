# 0064 — Bound clipboard writes by the invocation frame

Status: Accepted

## Decision

The approved [#651](https://github.com/ryancinsight/metis/issues/651) contract for 0.6.0 admits a nonempty UTF-8 string only if its entire `clipboard.write` invocation fits a single payload. The producer checks the byte length before copying. Decoding checks the same bound, validates UTF-8 and consumes the complete input. Responses cannot acknowledge more bytes than the request permits.

## Derivation

Version 1 carries an 84-byte token, two 2-byte identifier lengths, a 4-byte body length, the 9-byte plugin name and 5-byte operation name, and a 4-byte text length. The frame header is outside this budget. For text of length n the payload is n + 110 bytes, so 1 ≤ n ≤ 65,426 is necessary and sufficient. The codec uses the shared invocation prefix and the identifier lengths. Changing a field requires rechecking the registered operation.

The direct provider and browser retain independent 1 MiB ceilings. Raising the frame limit affects every message. Chunking requires a reassembly protocol. Deferring rejection to encoding would still allow a request that cannot round-trip.

## Verification

The public frame test sends one byte, a mixed-width string just below the limit and a multi-byte string at the limit through both codecs. The registered command fills exactly 65,536 payload bytes. Adjacent excess, the old body-only boundary and the former 1 MiB limit must fail. Browser admission and direct provider writes remain separate contracts.
