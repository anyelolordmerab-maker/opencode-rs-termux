#!/usr/bin/env bash
# Agent adapter for `rust-anything go --agent`.
#
# Reads the prompt on stdin, then tries the verified free Apinex models in
# order.  The key is only read from APINEX_API_KEY and is never printed.
set -euo pipefail

PROMPT="$(cat)"
if [ -z "$PROMPT" ]; then
  echo "empty prompt" >&2
  exit 2
fi
if [ -z "${APINEX_API_KEY:-}" ]; then
  echo "APINEX_API_KEY is not set" >&2
  exit 2
fi

DEFAULT_MODELS=(
  "free/deepseek-v4.1-flash"
  "free/deepseek-v4-flash-0731"
  "free/deepseek-v4-pro-0813"
  "free/glm-5.3"
  "free/glm-5.3-flash"
  "free/gpt-6-luna"
  "free/qwen-3.8-max"
  "free/minimax-m3.1-flash"
  "free/gemini-4-hydrogen"
)
if [ -n "${APINEX_MODELS:-}" ]; then
  # shellcheck disable=SC2206
  MODELS=(${APINEX_MODELS})
else
  MODELS=("${DEFAULT_MODELS[@]}")
fi

for model in "${MODELS[@]}"; do
  echo "apinex-agent: trying $model" >&2
  if opencode run --model "apinex/$model" "$PROMPT"; then
    exit 0
  fi
  echo "apinex-agent: $model failed, rotating" >&2
done

echo "apinex-agent: all models failed" >&2
exit 1
