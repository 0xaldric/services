//! `GET /api/v1/{network}/uniswap/v3/pools/{pool}/ticks`

use {
    super::TickEntry,
    crate::{
        api::{ApiError, AppState, latest_indexed_block},
        db::uniswap_v3 as db,
    },
    alloy_primitives::Address,
    axum::{
        extract::{Path, State},
        response::{IntoResponse, Json, Response},
    },
    serde::Serialize,
    std::sync::Arc,
};

#[derive(Serialize)]
pub struct TicksResponse {
    pub block_number: u64,
    pub pool: Address,
    pub ticks: Vec<TickEntry>,
}

/// All non-zero ticks for one pool, sorted by `tick_idx`.
pub async fn get_ticks(
    State(state): State<Arc<AppState>>,
    Path((_network, pool)): Path<(String, Address)>,
) -> Result<Response, ApiError> {
    // `block_number` is read first so the envelope is never *newer* than the
    // tick data (the indexer can advance between the two reads, never regress) —
    // the same invariant the by-ids endpoint documents. Reading the two
    // concurrently (e.g. `tokio::join!`) would break it: the tick query can
    // snapshot before an indexer commit while the block query reads the
    // checkpoint after it, yielding a block newer than the returned ticks.
    let block = latest_indexed_block(&state).await?;
    let ticks = db::get_ticks(&state.db, &pool).await?;

    Ok(Json(TicksResponse {
        block_number: block,
        pool,
        ticks: ticks.into_iter().map(TickEntry::from).collect(),
    })
    .into_response())
}
