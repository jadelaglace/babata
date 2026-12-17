# Verification and data contracts

Choose cases that prove the claim. Use the smallest relevant set from normal,
invalid, boundary, timeout/cancellation, retry, concurrency, authorization and
recovery paths. Mark non-applicable cases with a reason; never invent a universal
percentage or quota.

| Claim | Observable evidence |
| --- | --- |
| Functional behavior | Exact result and scope denominator with build/input identity |
| Cross-boundary contract | Valid input accepted; invalid input rejected without false success; boundary readback |
| External path | Authorized real-path conditions and measured body/assets; fixture is not enough |
| Recovery | Isolated rebuild/restore, integrity checks and explicit missing/failed list |

Keep route maturity, runtime availability, authorization, per-item result, input
completeness, processing status and user acceptance separate. A local fixture
passing does not enable a runtime capability. An authorized stop or skip is a
valid scoped result and does not grant permission to advance.
