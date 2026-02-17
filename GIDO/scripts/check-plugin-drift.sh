#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_DIR="${ROOT_DIR}/marketplace/plugins/gido"
MIRROR_DIR=""

for candidate in "${ROOT_DIR}/../.gido/plugins/gido" "${ROOT_DIR}/.gido/plugins/gido"; do
  if [[ -d "${candidate}" ]]; then
    MIRROR_DIR="${candidate}"
    break
  fi
done

if [[ ! -d "${SOURCE_DIR}" ]]; then
  printf "source directory not found: %s\n" "${SOURCE_DIR}" >&2
  exit 2
fi

if [[ -z "${MIRROR_DIR}" ]]; then
  printf "mirror directory not found: %s\n" "${ROOT_DIR}/../.gido/plugins/gido" >&2
  exit 2
fi

diff_output="$(diff -ruN --exclude='.git' --exclude='.DS_Store' "${SOURCE_DIR}" "${MIRROR_DIR}" || true)"

if [[ -n "${diff_output}" ]]; then
  printf "plugin drift detected between source and mirror\n" >&2
  printf "%s\n" "${diff_output}" >&2
  exit 1
fi

printf "plugin trees are in sync\n"
