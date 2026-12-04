# [2026-11-20] ingest | Session: V-6 Kostenlimit technisch
KI-Schutz-Proxy (common/env/ai-guard) eingebaut: hält den echten Schlüssel, erzwingt Obergrenzen (150 Anfragen, 600k/60k Tokens, ein Modell, kein Streaming, max_tokens 1024). Anwendungen sehen den Schlüssel nie. Mit Fake-Upstream getestet, K6 über den Proxy bestanden. Arbeitsbereiche neu erzeugt.
