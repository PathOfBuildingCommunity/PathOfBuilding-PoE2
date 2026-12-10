//! `cargo run --example eval -- <lua-file>`: boots the oracle and prints the JSON
//! result of the Lua chunk (which must return a JSON-serialisable value).
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("lua file");
    let code = std::fs::read_to_string(&path)?;
    let oracle = pob_oracle::Oracle::boot(&pob_oracle::Oracle::repo_root())?;
    let v = oracle.eval_json(&code)?;
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}
