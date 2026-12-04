"""Run only in the explicit CI witness against a pinned Vibe checkout."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
vibe = Path(sys.argv[1]).resolve()
pin = "b5a0829b5eb13f342be4c8bfeb4d72213831c237"
assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=vibe, text=True).strip() == pin
env = dict(os.environ, PYTHONPATH=str(vibe))
def run(*args, **kwargs):
    return subprocess.run(args, check=True, timeout=180, **kwargs)

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    source = work / "bridge_identity.vibe"
    projection = work / "contract.txt"
    shutil.copyfile(root / "fixtures/bridge_identity.vibe", source)
    cli = [sys.executable, "-c", "from vibe.cli import main; import sys; sys.exit(main(sys.argv[1:]))"]
    run(*cli, "native-contract", str(source), "--out", str(projection), cwd=vibe, env=env)
    run(*cli, "compile", str(source), "--no-cache", cwd=vibe, env=env)
    artifact = source.with_suffix(".rs")
    assert projection.read_bytes() == (root / "fixtures/bridge_identity.contract").read_bytes()
    run("cargo", "+1.85.0", "run", "--offline", "--locked", "--manifest-path",
        str(vibe / "native/verifier/Cargo.toml"), "--", str(projection), str(artifact))
    library = work / "libbridge_native.rlib"
    run("rustc", "+1.85.0", "--edition=2021", "--crate-name", "bridge_native",
        "--crate-type", "rlib", str(artifact), "-o", str(library))
    harness = work / "witness.rs"
    harness.write_text('fn main() { let (e,d) = bridge_native::bridge_identity(369.0,-9.0); assert_eq!(e.to_bits(),(-9.0f64).to_bits()); assert_eq!(d.to_bits(),369.0f64.to_bits()); println!("elapsed={} ms",e); println!("distance={} cm",d); }\n', encoding="utf-8")
    exe = work / "witness"
    run("rustc", "+1.85.0", "--edition=2021", str(harness), "--extern", f"bridge_native={library}", "-o", str(exe))
    native = run(str(exe), capture_output=True, text=True).stdout.splitlines()
    vm = run("cargo", "+1.85.0", "run", "--offline", "--locked", "--example", "intent", "--", str(projection),
             cwd=root, capture_output=True, text=True).stdout.splitlines()
    assert native == vm[:2] == ["elapsed=-9 ms", "distance=369 cm"]
    print("Pinned Vibe export, artifact verification, native execution and VM output agree.")
