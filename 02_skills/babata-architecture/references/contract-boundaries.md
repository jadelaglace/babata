# Contract boundaries

For each boundary, capture only fields relevant to the risk:

- responsibility and owner;
- allowed callers and dependencies;
- input/output schema, identity and version;
- authoritative data class and permitted writer;
- invariants, authorization and readiness conditions;
- error, cancellation, retry and idempotency behavior;
- cleanup, recovery and reconciliation after interruption.

Keep physical technology and paths project-specific. Distinguish an external
object, content revision, observation, byte blob and path occurrence when
provenance matters. Equal bytes do not necessarily mean equal contextual objects.
Validate before canonical admission, then read back durable records and bytes.
A failed finalize or readback must not create a falsely ready state.

Derived output may be deleted and rebuilt only from declared inputs. It must not
erase authoritative originals, human decisions, context occurrences or shared
references. A material restore belongs in an isolated root and does not switch
the active root automatically.
