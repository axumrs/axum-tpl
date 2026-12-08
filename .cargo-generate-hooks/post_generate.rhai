let use_embed = variable::get("use_embed");
let use_askama = variable::get("use_askama");

if !use_embed {
    system::command("rm", ["-rf", "assets"]);
}

if !use_askama {
    system::command("rm", ["-rf", "templates"]);
}

// system::command("rm", ["-rf", ".cargo-generate-hooks"]);