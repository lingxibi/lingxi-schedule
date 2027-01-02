//SPDX-License-Identifier: MIT
//Copyright (c) 2026 <lingxibi>

mod check;
mod clients;
mod games;
mod json;
mod models;
#[path = "../ui/mod.rs"]
mod ui;
use crate::clients::ui::clients_cache;
use crate::ui::ui;

#[tokio::main]
async fn main() {
    if let Err(e) = clients_cache().await {
        eprintln!("Error: {}", e)
    };

    ui("dota2").await;
}
