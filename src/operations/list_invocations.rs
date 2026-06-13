use std::hash::Hasher;

use base64::Engine;
use serde::{Deserialize, Serialize};
use sqlx::{QueryBuilder, Sqlite};
use uuid::Uuid;

use crate::{
    app_context::AppContext, models::invocation::{InvocationPreview, InvocationSchema::{self, *}}, types::AppResult
};

#[derive(Deserialize)]
pub struct ListInvocationsInput {
    pub filters: Option<InvocationFilter>,
    pub order: Option<InvocationOrder>,
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

#[derive(Serialize)]
pub struct ListInvocationsOutput {
    pub data: Vec<InvocationPreview>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Deserialize, Serialize)]
pub struct InvocationFilter {
    pub provider: Option<StringFilter>,
    pub model: Option<StringFilter>,
    pub stop_reason: Option<StringFilter>,
    pub output_tokens: Option<RangeFilter<i64>>,
    pub tool_call_count: Option<RangeFilter<i64>>,
    pub duration_ms: Option<RangeFilter<i64>>,
    pub started_at: Option<RangeFilter<i64>>,
}
#[derive(Deserialize, Serialize, schemars::JsonSchema)]
pub struct InvocationOrder {
    pub field: InvocationSchema,
    pub direction: OrderDir,
}
#[derive(Default, Deserialize, Serialize, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderDir {
    #[default]
    Desc,
    Asc,
}
impl std::fmt::Display for OrderDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            OrderDir::Desc => "desc",
            OrderDir::Asc => "asc",
        })
    }
}
const DEFAULT_LIMIT: i64 = 20;
const MAXIMUM_LIMIT: i64 = 50;

pub async fn list_invocations(
    context: &AppContext,
    input: ListInvocationsInput,
) -> AppResult<ListInvocationsOutput> {
    let limit = input.limit.unwrap_or(DEFAULT_LIMIT);
    let mut limit = std::cmp::min(limit, MAXIMUM_LIMIT);

    // request an extra item to check if more data will be returned once this query runs
    limit += 1;

    let mut qb = build_query_for_preview();
    let mut has_where = false;
    let mut current_filter_hash = None;

    match input.cursor.as_ref() {
        Some(c_payload) => {
            let cursor = CursorPayload::decode_base64(c_payload.as_bytes()).map_err(|e| app_error!(e))?;

            if let Some(filter) = input.filters.as_ref() {
                let hash = filter_hash(filter)?;

                current_filter_hash = Some(hash);
            }

            if cursor.filter_hash != current_filter_hash {
                raise!(InvalidArgument, "Incompatible cursor for this filter combination. Try again after clearing the cursor.");
            }

            // generate a simplified ordering clause if last_value was missing
            // this happens when no ordering was specified by the caller
            // and system generated a default ordering
            match cursor.last_value {
                Some(last_value) => {
                    // WHERE (<sort_column>, id) < or > (last_value, last_id)
                    let ordering_field = cursor.order.field;
                    let op = if cursor.order.direction == OrderDir::Desc {
                            "<"
                        } else {
                            ">"
                        };
                    qb.push(format_args!(
                        " WHERE ({}, {}) {} (",
                        ordering_field,
                        Id,
                        op,
                    ));
                    qb.push_bind(last_value);
                    qb.push(", ");
                    qb.push_bind(cursor.last_id);
                    qb.push(") ");
                },
                None => {
                    // WHERE id < last_id (we sort by desc by default)
                    qb.push(format_args!(
                        " WHERE {} < {}",
                        Id,
                        OrderDir::default(),
                    ));
                },
            }

            has_where = true;
        }
        _ => {
            // no cursor, fresh query
        }
    }

    if let Some(filters) = input.filters {
        apply_filters(filters, &mut qb, &mut has_where);
    }

    qb.push(" ORDER BY ");
    match input.order.as_ref() {
        Some(order) => {
            qb.push(format_args!(
                " ({field} {dir}, {} {dir})",
                Id,
                field=order.field,
                dir=order.direction,
            ));
        }
        None => {
            qb.push(format_args!(
                " {} {} ",
                Id,
                OrderDir::default(),
            ));
        }
    }
    qb.push(" LIMIT ");
    qb.push_bind(limit);

    tracing::info!("Query: {:?}", qb.sql());

    let mut invocations = qb
        .build_query_as::<InvocationPreview>()
        .fetch_all(context.pool())
        .await?;

    let mut has_more = false;
    // not likely to overflow so it's okay to cast
    if Some(invocations.len() as i64) > input.limit {
        // remove the extra item we requested
        has_more = true;
        invocations.pop();
    }

    let next_cursor = match invocations.last() {
        Some(last) => Some(CursorPayload {
            last_value: match input.order.as_ref() {
                Some(order) => {
                    serde_json::Value::from(last).get(order.field.as_str()).cloned()
                }
                None => None,
            },
            order: input.order.unwrap_or(InvocationOrder {
                field: Id,
                direction: OrderDir::default()
            }),
            last_id: last.id,
            filter_hash: current_filter_hash,
        }.encode_base64()?),
        None => None,
    };

    Ok(ListInvocationsOutput {
        data: invocations,
        next_cursor,
        has_more,
    })
}

#[derive(Deserialize, Serialize)]
struct CursorPayload {
    order: InvocationOrder,
    last_value: Option<serde_json::Value>,
    last_id: Uuid,
    filter_hash: Option<u64>,
}
impl_try_from_vec!(ref CursorPayload);

impl CursorPayload {
    fn encode_base64(self) -> AppResult<String> {
        let bytes = serde_json::to_vec(&self)
            .map_err(|e| app_error!("failed to encode cursor payload: {:#?}", e))?;

        Ok(base64::engine::general_purpose::STANDARD
            .encode(&bytes))
    }

    fn decode_base64<T: AsRef<[u8]>>(payload: T) -> AppResult<Self> {
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(payload)
            .map_err(|e| app_error!("failed to decode cursor payload: {:#?}", e))?;

        Self::try_from(decoded.as_slice()).map_err(|e| app_error!(e))
    }
}

impl From<CursorPayload> for serde_json::Value {
    #[inline]
    fn from(value: CursorPayload) -> Self {
        serde_json::json!(value)
    }
}

fn filter_hash(filter: &InvocationFilter) -> AppResult<u64> {
    let mut hasher =twox_hash::XxHash64::default();

    let json_payload = serde_json::to_vec(&filter)
        .map_err(|e| app_error!("failed to compute filter hash: {}", e))?;

    hasher.write(&json_payload);

    Ok(hasher.finish())
}

fn build_query_for_preview() -> QueryBuilder<Sqlite> {
    let cols = [
        Id, Provider, Model, StopReason,
        InputTokens, OutputTokens, TotalTokens,
        CachedTokens, ReasoningTokens,
        DurationMs, TtftMs, ToolCallCount, CreatedAt,
    ]
    .map(InvocationSchema::as_str)
    .join(", ");

    QueryBuilder::<Sqlite>::new(format!("SELECT {cols} FROM {}", Table.as_str()))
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
    if let Some(v) = filter.provider {
        apply_string_filter(InvocationSchema::Provider, v, qb, has_where);
    }
    if let Some(v) = filter.model {
        apply_string_filter(InvocationSchema::Model, v, qb, has_where);
    }
    if let Some(v) = filter.stop_reason {
        apply_string_filter(InvocationSchema::StopReason, v, qb, has_where);
    }
    if let Some(v) = filter.output_tokens {
        apply_i64_range_filter(InvocationSchema::TotalTokens.as_str(), v, qb, has_where);
    }
    if let Some(v) = filter.tool_call_count {
        apply_i64_range_filter(InvocationSchema::ToolCallCount.as_str(), v, qb, has_where);
    }
    if let Some(v) = filter.duration_ms {
        apply_i64_range_filter(InvocationSchema::DurationMs.as_str(), v, qb, has_where);
    }
    if let Some(v) = filter.started_at {
        apply_i64_range_filter(InvocationSchema::CreatedAt.as_str(), v, qb, has_where);
    }
}

// #[inline]
// fn apply_set_filter(
//     col: InvocationSchema,
//     filter: SetFilter,
//     qb: &mut QueryBuilder<Sqlite>,
//     has_where: &mut bool,
// ) {
//     let col = col.as_str();
//     match filter {
//         SetFilter::Eq(uuid) => {
//             push_separator(qb, has_where);
//             qb.push(format_args!("{col} = "));
//             qb.push_bind(uuid);
//         }
//         SetFilter::In(uuids) => {
//             push_separator(qb, has_where);
//             qb.push(format_args!("{col} IN ("));
//             let mut list = qb.separated(", ");
//             for uuid in uuids {
//                 list.push_bind(uuid);
//             }
//             qb.push(")");
//         }
//         SetFilter::IsNull => {
//             push_separator(qb, has_where);
//             qb.push(format_args!("{col} IS NULL"));
//         }
//     }
// }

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

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetFilter {
    Eq(Uuid),
    In(Vec<Uuid>),
    IsNull,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StringFilter {
    Eq(String),
    In(Vec<String>),
    IsNull,
}
#[derive(Deserialize, Serialize)]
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
