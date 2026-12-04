"""Disposable, pinned native API witness. Never opens an existing user store."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
GEN = "8f53e37389cd82c50fff6378840dff06a130d379"
MEM = "d6e5ab1bead458d9af37636d2e81782bf4314276"

def run(*args, **kwargs):
    return subprocess.run(args, check=True, timeout=180, **kwargs)

def pin(path, expected):
    assert subprocess.check_output(["git","rev-parse","HEAD"], cwd=path, text=True).strip() == expected

def source(seed):
    return f"https://github.com/MichaelWave369/PhiGenesis/blob/{GEN}/experiments/phi_genesis_007.py#fixture-seed-{seed}"

def digest(s):
    return hashlib.sha256(s.encode("ascii")).hexdigest()

def recover(db, manifest, output):
    from phimemory9 import MemoryEngine
    expected=json.loads(manifest.read_text())
    result=[]
    with MemoryEngine(db) as engine:
        for e in expected:
            row=engine.memory(e["id"])
            assert row["status"]=="active" and row["source_ref"]==source(e["seed"])
            assert digest(row["content"])==row["fingerprint"]==e["digest"]
            assert [event["stage"] for event in engine.events(e["id"])]==["ENTER","BIRTH"]
            result.append(row["content"])
    output.write_text(json.dumps(result))

def main(gen,mem):
    pin(gen,GEN); pin(mem,MEM)
    sys.path.insert(0,str(mem/"src"))
    from phimemory9 import MemoryEngine
    spec=importlib.util.spec_from_file_location("phi007",gen/"experiments/phi_genesis_007.py")
    module=importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    assert module.P==31
    run("cargo","+1.85.0","build","--offline","--locked","--example","living",cwd=ROOT)
    exe=ROOT/"target/debug/examples/living"
    env=dict(os.environ,PYTHONPATH=str(mem/"src"))
    with tempfile.TemporaryDirectory() as tmp:
        directory=Path(tmp); db=directory/"fixture.sqlite3"; manifest=directory/"manifest.json"; output=directory/"recovered.json"
        assert not db.exists()
        expected=[]; oracles=[]; anchors=[]
        with MemoryEngine(db) as engine:
            blob=engine.create_blob("LOGOS R0.6 synthetic relations")
            for seed in range(9):
                rng=random.Random(seed)
                world=[(rng.randrange(1,31),rng.randrange(31)) for _ in range(3)]
                xs=sorted(rng.sample(range(31),2))
                learned=[module.infer([(x,module.apply(f,x)) for x in xs]) for f in world]
                seq=[rng.randrange(3) for _ in range(9)]
                candidate=module.program(learned,seq)
                def oracle(x):
                    for i in seq:
                        a,b=world[i]; x=(a*x+b)%31
                    return x
                obs=[oracle(x) for x in xs]
                assert candidate==module.infer(list(zip(xs,obs)))
                packet=bytes([0xDB,1,*candidate,xs[0],obs[0],xs[1],obs[1]]).hex()
                mid=engine.enter(blob,packet,source(seed))
                expected.append(dict(id=mid,seed=seed,digest=digest(packet)))
                oracles.append([oracle(x) for x in range(31)])
                anchors.append(xs)
        manifest.write_text(json.dumps(expected))
        run(sys.executable,__file__,"recover",str(db),str(manifest),str(output),env=env)
        recovered=json.loads(output.read_text())
        assert len(recovered)==9
        count=0
        for packet,truth,xs in zip(recovered,oracles,anchors):
            actual=list(map(int,run(str(exe),packet,capture_output=True,text=True).stdout.strip().split(",")))
            assert actual==truth
            count+=sum(actual[x]==truth[x] for x in range(31) if x not in xs)
            bad=bytearray.fromhex(packet); bad[2]=bad[2]%30+1
            assert subprocess.run([str(exe),bad.hex()],capture_output=True,timeout=15).returncode!=0
        assert count==261
        print("9 restored relations; 261/261 held-out evaluations; 9/9 coefficient tampering refused.")
        # Cold recovery rejects retirement and content corruption against the external manifest.
        with MemoryEngine(db) as engine:
            engine.death(expected[0]["id"],"fixture negative control")
        assert subprocess.run([sys.executable,__file__,"recover",str(db),str(manifest),str(output)],env=env,capture_output=True,timeout=30).returncode!=0
        with MemoryEngine(db) as engine:
            engine.restore(expected[0]["id"],"fixture restore")
            # Use a different still-active record for the integrity negative control.
            engine.db.execute("UPDATE memories SET content=? WHERE id=?",("00",expected[1]["id"]))
            engine.db.commit()
        # Isolate the altered record so failure is not caused by the earlier lifecycle events.
        manifest.write_text(json.dumps([expected[1]]))
        assert subprocess.run([sys.executable,__file__,"recover",str(db),str(manifest),str(output)],env=env,capture_output=True,timeout=30).returncode!=0
        print("Retirement and altered persisted content refused.")
if __name__=="__main__":
    if sys.argv[1]=="recover":
        recover(*map(Path,sys.argv[2:]))
    else:
        main(*[Path(p).resolve() for p in sys.argv[1:]])
