#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# bench/redact.sh <file>...: scrub URL passwords from logs before they are committed.
sed -i -E 's#((postgres(ql)?|redis|valkey)://[^:/@ ]*:)[^@ ]+@#\1REDACTED@#g' "$@"
