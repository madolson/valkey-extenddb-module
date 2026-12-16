// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `AuthorizationStore`: the policy, boundary, tag and session reads of
//! request authorization. Each read goes to Valkey (no caching).

use extenddb_storage::authorization_store::{AuthorizationStore, SessionData};
use extenddb_storage::management_store::OpResult;
use futures::future::BoxFuture;

use super::{ValkeyCatalog, d, d_str, parse_ts, rfc3339};

/// Session tags as stored (a JSON array of `{Key, Value}` or an object), as
/// storage-sqlite reads them.
fn session_tags(text: Option<&str>) -> Vec<(String, String)> {
    let Some(v) = text.and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()) else { return Vec::new() };
    if let Some(arr) = v.as_array() {
        arr.iter()
            .filter_map(|t| match (t.get("Key").and_then(|k| k.as_str()), t.get("Value").and_then(|x| x.as_str())) {
                (Some(k), Some(val)) => Some((k.to_owned(), val.to_owned())),
                _ => None,
            })
            .collect()
    } else if let Some(obj) = v.as_object() {
        obj.iter().filter_map(|(k, val)| val.as_str().map(|s| (k.clone(), s.to_owned()))).collect()
    } else {
        Vec::new()
    }
}

macro_rules! own {
    ($($v:ident),*) => { $(let $v = $v.to_owned();)* };
}

impl AuthorizationStore for ValkeyCatalog {
    fn fetch_user_policies(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Vec<String>>> {
        own!(account_id, user_name);
        Box::pin(async move {
            Ok(self.policy_texts(&account_id, "user", &user_name).await?.into_iter().map(|(_, doc, _)| doc).collect())
        })
    }

    fn fetch_user_group_policies(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, user_name);
        Box::pin(async move {
            let groups = self.members(&self.k(&["ugrp", &account_id, &user_name]), "fetch_user_group_policies").await?;
            let mut out = Vec::new();
            for g in groups {
                for (_, doc, _) in self.policy_texts(&account_id, "group", &g).await? {
                    out.push((g.clone(), doc));
                }
            }
            Ok(out)
        })
    }

    fn fetch_user_boundary(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        own!(account_id, user_name);
        Box::pin(async move { self.hget(&self.bnd(&account_id, "user", &user_name), "d", "fetch_user_boundary").await })
    }

    fn fetch_role_policies(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Vec<String>>> {
        own!(account_id, role_name);
        Box::pin(async move {
            Ok(self.policy_texts(&account_id, "role", &role_name).await?.into_iter().map(|(_, doc, _)| doc).collect())
        })
    }

    fn fetch_role_boundary(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        own!(account_id, role_name);
        Box::pin(async move { self.hget(&self.bnd(&account_id, "role", &role_name), "d", "fetch_role_boundary").await })
    }

    /// The newest session of that name (`sessname:` pointer); `None` once it expired.
    fn fetch_session_data(&self, account_id: &str, role_name: &str, session_name: &str) -> BoxFuture<'_, OpResult<Option<SessionData>>> {
        own!(account_id, role_name, session_name);
        Box::pin(async move {
            let p = self.k(&["sessname", &account_id, &role_name, &session_name]);
            let Some(token) = self.hget(&p, "t", "fetch_session_data").await? else { return Ok(None) };
            let Some(r) = self.get(&self.sess(&token), "fetch_session_data").await? else { return Ok(None) };
            let m = d(&r);
            if let Ok(expires) = parse_ts(&d_str(&m, "expires_at"))
                && expires < time::OffsetDateTime::now_utc()
            {
                return Ok(None);
            }
            Ok(Some(SessionData {
                session_policy: r.get("pol").cloned(),
                session_tags: session_tags(r.get("tags").map(String::as_str)),
                created_at: rfc3339(&d_str(&m, "created_at")),
            }))
        })
    }

    fn fetch_user_tags(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, user_name);
        Box::pin(async move { self.hgetall(&self.k(&["utag", &account_id, &user_name]), "fetch_user_tags").await })
    }

    fn fetch_role_tags(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, role_name);
        Box::pin(async move { self.hgetall(&self.k(&["rtag", &account_id, &role_name]), "fetch_role_tags").await })
    }

    fn fetch_resource_tags(&self, arn: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(arn);
        Box::pin(async move { self.hgetall(&crate::meta::resource_tags_key(&self.cat, &arn), "fetch_resource_tags").await })
    }

    fn fetch_user_created_at(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        own!(account_id, user_name);
        Box::pin(async move {
            let r = self.get(&self.usr(&account_id, &user_name), "fetch_user_created_at").await?;
            Ok(r.and_then(|r| rfc3339(&d_str(&d(&r), "created_at"))))
        })
    }

    fn fetch_role_created_at(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        own!(account_id, role_name);
        Box::pin(async move {
            let r = self.get(&self.role(&account_id, &role_name), "fetch_role_created_at").await?;
            Ok(r.and_then(|r| rfc3339(&d_str(&d(&r), "created_at"))))
        })
    }
}
