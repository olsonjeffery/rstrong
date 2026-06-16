#![feature(test)]
#![deny(warnings)]
extern crate cucumber;
extern crate test;

extern crate anyhow;

use anyhow::Result;

use cucumber::{writer, World, WriterExt};
use tests::common;

use std::fs;

#[tokio::main]
async fn main() -> Result<()> {
    run_specs().await
}

pub async fn run_specs() -> Result<()> {
    let file = fs::File::create(dbg!(format!("./specs-results.json"))).unwrap();
    let json_writer = writer::Json::new(file);

    common::SpecsWorld::cucumber()
        .with_writer(
            writer::Basic::stdout()
                .summarized()
                .tee::<common::SpecsWorld, _>(json_writer)
                .normalized(),
        )
        .run("features")
        .await;
    Ok(())
}
