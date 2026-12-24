// Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
// Adapted from https://github.com/bboxy450/lanternkit games/horde/examples/horde_model.rs
// Lanternkit • https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md • Keep origin and credit reuse.
// Adapted from Lanternmarch 2 https://github.com/bboxy450/lanternmarch2
use bbt_yarn::model::corpus::export;
use std::path::Path;
macro_rules! tide {
 ($module:ident,$stale:expr,[$($fair:tt)*])=>{
 bbt_yarn::protocol! {
 pub mod $module {
 state { tooth: bool = true; bridge: bool = true; caught: bool = false; }
 events { Strike; Rescue; Repair; Replay; }
 on Strike {
 case hit when tooth => { set tooth = false; set bridge = $stale; preserve caught; }
 case spent when !tooth => { preserve tooth,bridge,caught; ignore Disabled; }
 }
 on Rescue {
 $($fair)*
 case catch when !bridge && !caught => { set caught = true; preserve tooth,bridge; }
 case idle when bridge || caught => {preserve tooth,bridge,caught; ignore Disabled;}
 }
 on Repair {
 case restore when caught => {set tooth = true; set bridge = true; set caught = false;}
 case absent when !caught => {preserve tooth,bridge,caught; ignore Disabled;}
 }
 on Replay {
 case reset when !tooth => { set tooth = true; set bridge = true; set caught = false; }
 case ready when tooth => {preserve tooth,bridge,caught; ignore Disabled;}
 }
 #[predicate]
 fn falling(){ !bridge && !caught }
 #[predicate]
 fn safe(){ bridge || caught }
 #[invariant(id="TIDE-001")]
 fn supported(){ tooth == bridge }
 #[property(id="TIDE-002",leads_to(falling,safe))];
 }
 }
 };
}
tide!(Tide,false,[#[fair(weak)]]);
tide!(Stale,true,[#[fair(weak)]]);
tide!(Idle, false, []);
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: tides_model OUTPUT_DIRECTORY")?;
    let root = Path::new(&out);
    let mut manifest = String::new();
    for (model, expected) in [
        (Tide::model(), "pass"),
        (Stale::model(), "safety"),
        (Idle::model(), "liveness"),
    ] {
        export(model, expected, root, &mut manifest)?;
    }
    std::fs::write(root.join("manifest.tsv"), manifest)?;
    Ok(())
}
