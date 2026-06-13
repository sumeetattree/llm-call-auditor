use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use sqlx::{Execute, QueryBuilder, Sqlite, Statement};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    app_context::AppContext,
    app_error::AppError,
    models::invocation::{Invocation, InvocationSchema},
    types::AppResult,
};

#[derive(Deserialize)]
pub struct ListInvocationsInput {
    /// A list of field selections to return from the query. If `None`, all columns are returned
    pub selection: Option<HashSet<InvocationSchema>>,
    pub filters: Option<InvocationFilter>,
    pub limit: Option<i64>,
    pub cursor_created_at: Option<OffsetDateTime>,
    pub cursor_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct ListInvocationsResponse {
    pub data: Vec<Invocation>,
    pub next_cursor_created_at: Option<OffsetDateTime>,
    pub next_cursor_id: Option<Uuid>,
    pub has_more: bool,
}

#[derive(Deserialize)]
pub struct InvocationFilter {
    pub request_uid: Option<SetFilter>,
    pub provider: Option<StringFilter>,
    pub model: Option<StringFilter>,
    pub stop_reason: Option<StringFilter>,
    pub total_tokens: Option<RangeFilter<i64>>,
    pub tool_call_count: Option<RangeFilter<i64>>,
    pub created_at: Option<RangeFilter<OffsetDateTime>>,
}

pub async fn list_invocations(
    context: &AppContext,
    mut input: ListInvocationsInput,
) -> AppResult<ListInvocationsResponse> {
    // request an extra item to check if there is more data after this query runs
    input.limit.as_mut().map(|l| *l += 1);

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(format!(
        "SELECT * FROM {}",
        InvocationSchema::Table.as_str()
    ));
    let mut has_where = false;

    match (input.cursor_created_at, input.cursor_id) {
        (Some(c_created_at), Some(c_id)) => {
            qb.push(format_args!(
                " WHERE ({}, {}) < (",
                InvocationSchema::CreatedAt.as_str(),
                InvocationSchema::Id.as_str(),
            ));
            qb.push_bind(c_created_at);
            qb.push(", ");
            qb.push_bind(c_id);
            qb.push(") ");

            has_where = true;
        }
        _ => {
            // no cursor, fresh query
        }
    }

    if let Some(filters) = input.filters {
        apply_filters(filters, &mut qb, &mut has_where);
    }

    qb.push(format_args!(
        " ORDER BY ({} DESC, {} DESC) LIMIT ",
        InvocationSchema::CreatedAt.as_str(),
        InvocationSchema::Id.as_str()
    ));
    qb.push_bind(input.limit);

    tracing::info!("Query: {:?}", qb.sql());

    let mut invocations = qb
        .build_query_as::<Invocation>()
        .fetch_all(context.pool())
        .await?;

    let mut has_more = false;
    // not likely to overflow so it's okay to convert directly
    if Some(invocations.len() as i64) > input.limit {
        // remove the extra item we requested
        has_more = true;
        invocations.pop();
    }

    let (next_cursor_created_at, next_cursor_id) = match invocations.last() {
        Some(last) => (Some(last.created_at_utc()?), Some(last.id)),
        None => (None, None),
    };

    Ok(ListInvocationsResponse {
        data: invocations,
        next_cursor_created_at,
        next_cursor_id,
        has_more,
    })
}

#[inline]
fn push_separator(qb: &mut QueryBuilder<Sqlite>, has_where: &mut bool) {
    if *has_where {
        qb.push(" AND ");
    } else {
        qb.push(" WHERE ");
        *has_where = true;
    }
}

#[inline]
fn apply_filters(filter: InvocationFilter, qb: &mut QueryBuilder<Sqlite>, has_where: &mut bool) {
    if let Some(v) = filter.request_uid {
        apply_set_filter(InvocationSchema::RequestUid, v, qb, has_where);
    }
    if let Some(v) = filter.provider {
        apply_string_filter(InvocationSchema::Provider, v, qb, has_where);
    }
    if let Some(v) = filter.model {
        apply_string_filter(InvocationSchema::Model, v, qb, has_where);
    }
    if let Some(v) = filter.stop_reason {
        apply_string_filter(InvocationSchema::StopReason, v, qb, has_where);
    }
    if let Some(v) = filter.total_tokens {
        apply_i64_range_filter(InvocationSchema::TotalTokens.as_str(), v, qb, has_where);
    }
    if let Some(v) = filter.tool_call_count {
        apply_i64_range_filter(InvocationSchema::ToolCalls.as_str(), v, qb, has_where);
    }
    if let Some(v) = filter.created_at {
        apply_i64_range_filter(
            InvocationSchema::CreatedAt.as_str(),
            v.map(|dt| dt.unix_timestamp()),
            qb,
            has_where,
        );
    }
}

#[inline]
fn apply_set_filter(
    col: InvocationSchema,
    filter: SetFilter,
    qb: &mut QueryBuilder<Sqlite>,
    has_where: &mut bool,
) {
    let col = col.as_str();
    match filter {
        SetFilter::Eq(uuid) => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} = "));
            qb.push_bind(uuid);
        }
        SetFilter::In(uuids) => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} IN ("));
            let mut list = qb.separated(", ");
            for uuid in uuids {
                list.push_bind(uuid);
            }
            qb.push(")");
        }
        SetFilter::IsNull => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} IS NULL"));
        }
    }
}

#[inline]
fn apply_string_filter(
    col: InvocationSchema,
    filter: StringFilter,
    qb: &mut QueryBuilder<Sqlite>,
    has_where: &mut bool,
) {
    let col = col.as_str();
    match filter {
        StringFilter::Eq(s) => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} = "));
            qb.push_bind(s);
        }
        StringFilter::In(ss) => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} IN ("));
            let mut list = qb.separated(", ");
            for s in ss {
                list.push_bind(s);
            }
            qb.push(")");
        }
        StringFilter::IsNull => {
            push_separator(qb, has_where);
            qb.push(format_args!("{col} IS NULL"));
        }
    }
}

#[inline]
fn apply_i64_range_filter(
    col: &str,
    filter: RangeFilter<i64>,
    qb: &mut QueryBuilder<Sqlite>,
    has_where: &mut bool,
) {
    let op = match filter {
        RangeFilter::Gt(_) => ">",
        RangeFilter::Gte(_) => ">=",
        RangeFilter::Lt(_) => "<",
        RangeFilter::Lte(_) => "<=",
        RangeFilter::Eq(_) => "=",
    };
    let val = match filter {
        RangeFilter::Gt(v)
        | RangeFilter::Gte(v)
        | RangeFilter::Lt(v)
        | RangeFilter::Lte(v)
        | RangeFilter::Eq(v) => v,
    };
    push_separator(qb, has_where);
    qb.push(format_args!("{col} {op} "));
    qb.push_bind(val);
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetFilter {
    Eq(Uuid),
    In(Vec<Uuid>),
    IsNull,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StringFilter {
    Eq(String),
    In(Vec<String>),
    IsNull,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RangeFilter<T> {
    Gt(T),
    Gte(T),
    Lt(T),
    Lte(T),
    Eq(T),
}

impl<T> RangeFilter<T> {
    #[inline]
    pub fn map<U>(self, f: impl Fn(T) -> U) -> RangeFilter<U> {
        match self {
            RangeFilter::Gt(v) => RangeFilter::Gt(f(v)),
            RangeFilter::Gte(v) => RangeFilter::Gte(f(v)),
            RangeFilter::Lt(v) => RangeFilter::Lt(f(v)),
            RangeFilter::Lte(v) => RangeFilter::Lte(f(v)),
            RangeFilter::Eq(v) => RangeFilter::Eq(f(v)),
        }
    }
}
