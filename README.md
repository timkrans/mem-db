# mem-db
Core Functions TODOs
1. Core DB engine (must-have)
Append-only log or simple B-tree storage
Basic SQL subset or key-value interface
Persistence to disk
Crash recovery (WAL or replay log)
2. “Memory layer” (your differentiator)
Instead of over-claiming “LLM database,” define it concretely:
Store:
text chunks
metadata (timestamps, source, tags)
embeddings (optional but powerful)
Retrieval:
keyword search OR
vector similarity search (cosine / dot product)
3. Hybrid retrieval API (this is your hook)
Example:
store_memory(text, metadata)
query("what did I say about X?", top_k=5)
returns ranked structured + semantic results
This is where your project becomes “LLM-relevant” instead of just “DB clone.”
