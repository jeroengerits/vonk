# SemVer compares numeric identifiers without rounding them to jq's floating-point precision.
def number_key: [length, .];

def precedence:
    . as $version |
    split("+")[0] |
    capture("^(?<core>[0-9]+\\.[0-9]+\\.[0-9]+)(?:-(?<pre>[0-9A-Za-z.-]+))?$") //
        error("Invalid version: \($version)") |
    [(.core | split(".") | map(number_key)),
     (if .pre == null then [1]
      else [0, (.pre | split(".") | map(
        if test("^[0-9]+$") then [0,number_key] else [1,.] end))]
      end)];

def check_versions:
    if length != 2 then error("Expected baseline and current Cargo metadata") else . end |
    map(.packages | INDEX(.name)) | .[0] as $old | .[1] as $new |
    if ($new | length) == 0 then error("Empty workspace") else . end |
    ($new | keys[]) as $name |
    $old[$name].version as $from | $new[$name].version as $to |
    if $from == null then "\($name): new at \($to)"
    elif $from == $to then "\($name): unchanged at \($to)"
    else
        ($from | precedence) as $a | ($to | precedence) as $b |
        if $b <= $a then error("\($name): \($from) -> \($to) does not increase SemVer precedence")
        elif ($a[0][0] != $b[0][0] and $b[0][1] != ("0"|number_key)) or
             ($a[0][:2] != $b[0][:2] and $b[0][2] != ("0"|number_key))
        then error("\($name): reset lower components when increasing major or minor: \($from) -> \($to)")
        else "\($name): \($from) -> \($to)" end
    end;

def registry_updates:
    if length != 2 then error("Expected locked and updated dependency graphs") else . end |
    map([.packages[] | select(.source != null) | {name,version,source}] | sort) |
    .[0] as $locked | .[1] as $updated |
    if $locked == $updated then "No compatible dependency updates."
    else error("Cargo.lock update available: \({removed:($locked - $updated), added:($updated - $locked)})") end;

def direct_dependencies:
    .workspace_members as $members | (.packages | INDEX(.id)) as $packages |
    [.resolve.nodes[] | select(.id as $id | $members | index($id)) |
     .deps[].pkg | $packages[.] | select(.source != null) |
     if .source != "registry+https://github.com/rust-lang/crates.io-index"
     then error("Unsupported dependency registry: \(.source)") else [.name,.version] end] |
    unique[] | @tsv;

def check_latest($name; $locked):
    map(select((.name | ascii_downcase) == ($name | ascii_downcase) and .yanked == false)
        | .vers | select(split("+")[0] | contains("-") | not)) |
    (max_by(precedence) // error("No stable registry releases for \($name)")) as $latest |
    if $name == "sdl2" and $locked == "0.38.1" and $latest == "0.39.0"
    then "sdl2: retaining 0.38.1 because 0.39.0 fails to compile with unsafe_textures (E0107)."
    elif ($latest | precedence) > ($locked | precedence)
    then error("\($name): locked \($locked), latest stable \($latest); review the manifest requirement")
    else "\($name): \($locked) is current." end;
