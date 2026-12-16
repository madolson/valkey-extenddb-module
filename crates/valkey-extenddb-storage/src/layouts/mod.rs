// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Option layouts. Each option branch adds `pub mod <option>;` here, its
//! `<option>.rs`, and one match arm in `crate::layout::build`.
pub mod native_engine;
pub mod rust_module;
