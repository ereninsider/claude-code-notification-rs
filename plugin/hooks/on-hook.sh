#!/usr/bin/env bash
# on-hook.sh — bash wrapper for Stop, StopFailure, and Notification hook events
# Always exits 0. Never causes Claude Code to hang or show errors.

BINARY="${CLAUDE_PLUGIN_DATA}/bin/notification"
LOG_DIR="${CLAUDE_PLUGIN_DATA}/logs"
LOG_FILE="${LOG_DIR}/notification.log"
PLUGIN_JSON="${CLAUDE_PLUGIN_ROOT}/.claude-plugin/plugin.json"

mkdir -p "${LOG_DIR}"

PLUGIN_VERSION=$(jq -r '.version' "${PLUGIN_JSON}" 2>/dev/null || python3 -c "import json; print(json.load(open('${PLUGIN_JSON}'))['version'])" 2>/dev/null)
if [[ -z "${PLUGIN_VERSION}" ]]; then
  echo "$(date '+%Y-%m-%d %H:%M:%S') [claude-code-notification-rs] could not read version from ${PLUGIN_JSON}" >> "${LOG_FILE}"
  echo '{"systemMessage": "[claude-code-notification-rs] could not read plugin version. See logs at '"${LOG_FILE}"'"}'
  exit 0
fi

if [[ ! -x "${BINARY}" ]]; then
  echo "$(date '+%Y-%m-%d %H:%M:%S') [claude-code-notification-rs] binary not found or not executable at ${BINARY}" >> "${LOG_FILE}"
  echo '{"systemMessage": "[claude-code-notification-rs] binary not found. A new session may fix this, or see logs at '"${LOG_FILE}"'"}'
  exit 0
fi

BINARY_VERSION=$("${BINARY}" --version 2>/dev/null)
if [[ "${BINARY_VERSION}" != "${PLUGIN_VERSION}" ]]; then
  echo "$(date '+%Y-%m-%d %H:%M:%S') [claude-code-notification-rs] version mismatch: binary=${BINARY_VERSION} plugin=${PLUGIN_VERSION}" >> "${LOG_FILE}"
  echo '{"systemMessage": "[claude-code-notification-rs] version mismatch: binary='"${BINARY_VERSION}"' plugin='"${PLUGIN_VERSION}"'. A new session may fix this, or see logs at '"${LOG_FILE}"'"}'
  exit 0
fi

"${BINARY}" 2>>"${LOG_FILE}" || true

exit 0
