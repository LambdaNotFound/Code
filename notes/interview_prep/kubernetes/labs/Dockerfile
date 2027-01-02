# Fake vLLM whose port opens only after LOAD_SECONDS, like a server that is
# still loading weights. The simulator's own --startup-duration answers
# requests during that time, so a missing readiness probe would not show.
# docker build -t fake-vllm:lab . && kind load docker-image fake-vllm:lab --name lab
FROM ghcr.io/llm-d/llm-d-inference-sim:v1.2.0 AS sim
FROM busybox:1.37
COPY --from=sim /app/llm-d-inference-sim /app/llm-d-inference-sim
ENTRYPOINT ["/bin/sh", "-c", "sleep ${LOAD_SECONDS:-0}; exec /app/llm-d-inference-sim \"$@\"", "--"]
