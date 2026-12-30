# Allowed direct workspace dependencies, including optional and target-specific edges.
def allowed:
  {
    geometry: ["math"], spatial: ["geometry","math"], collision: ["geometry","math"],
    physics: ["collision","geometry","math"],
    camera: ["math"], field: ["math"], network: ["math"],
    region: ["math"], snap: ["math"], spline: ["math"],
    ecs: ["id"], hierarchy: ["ecs","math"], prefab: ["ecs","hierarchy"],
    recording: ["checksum","storage"], session: ["recording"],
    debug: ["checksum","render","session","text"],
    render: ["math","particle","shader"], text: ["render"], tilemap: ["animation"],
    asset: ["checksum"], pathfinding: ["board","geometry","math"],
    score: ["serialization","storage"], serialization: ["checksum"],
    app: ["time"], runtime: ["app","audio","render","window"], window: ["input","render"],
    sandbox: ["core"]
  };
def test_only:
  {recording: ["event"], collision: ["spatial"], ecs: ["debug","event","random","session"],
   debug: ["math","spatial"], render: ["animation"]};

.packages as $packages |
[$packages[].name] as $members |
$packages[] as $p |
($p.name | ltrimstr("vonk-")) as $name |
($p.manifest_path | test("[/\\\\]games[/\\\\]")) as $game |
if ($game or $name == "sandbox") and
   ([$p.dependencies[] | select(.kind == null) | .name] != ["vonk-core"]) then
  "\($p.name) must depend only on vonk-core at runtime"
else empty end,
($p.dependencies[] as $dep |
 ($dep.name | ltrimstr("vonk-")) as $target |
 (if $game then ["core"]
  elif $name == "core" then [$members[] | select(startswith("vonk-")) | ltrimstr("vonk-") | select(. != "sandbox" and . != "console")]
  else allowed[$name] // [] end
  + (if $dep.kind == "dev" then test_only[$name] // [] else [] end)) as $permitted |
 if ($members | index($dep.name)) != null or ($dep.name | startswith("vonk-")) then
   if ($permitted | index($target)) == null or ($dep.name | startswith("vonk-") | not) then
     "\($p.name) -> \($dep.name): forbidden \($dep.kind // "normal") dependency"
   elif $name == "core" and $dep.optional != true then
     "vonk-core -> \($dep.name) must be optional"
   elif (["score","runtime","window"] | index($target)) != null and $dep.uses_default_features then
     "\($p.name) -> \($dep.name): disable default features"
   elif ($name == "score" or
         $name == "runtime" and $target == "audio") and $dep.optional != true then
     "\($p.name) -> \($dep.name) must be optional"
   else empty end
 elif (["animation","audio","particle","render","text","tilemap","ecs","hierarchy","prefab","scene","ui"] | index($name)) != null then
    if $dep.optional and $dep.kind == null and
       (({render:["base64","gltf","image","pollster","wgpu"],text:["ab_glyph"],prefab:["serde","serde_json"]}[$name] // []) | index($dep.name)) != null then empty
    elif $dep.kind == "dev" and (["criterion","tempfile"] | index($dep.name)) != null then empty
   else "\($p.name) -> \($dep.name): external dependency outside the platform boundary" end
  elif $dep.kind != "dev" and (["math","geometry","spatial","collision","collection","string","shader"] | index($name)) != null then
   "\($p.name) -> \($dep.name): external runtime dependency"
 else empty end)
