"""Local converter-only timings. No guest code runs."""
from pathlib import Path
from statistics import median
import json,resource,subprocess,sys,time,platform
cli=Path(sys.argv[1]).resolve()
base=Path(__file__).resolve().parents[2]
print(platform.system(),platform.machine(), "release CLI, wall-clock including process startup")
def measure(args,n):
    elapsed=[]
    for _ in range(n):
        start=time.perf_counter()
        output=json.loads(subprocess.check_output([cli,*args]))
        elapsed.append((time.perf_counter()-start)*1000)
        assert output["ok"]
    print(args[0],n,"runs, median %.2f ms, min %.2f ms, max %.2f ms" % (median(elapsed),min(elapsed),max(elapsed)))
    return output["data"]
measure(["analyze",base/"tests/fixtures/windows-x86_64.exe"],20)
if len(sys.argv)>2:
    info=measure(["inspect-runtime",sys.argv[2]],3)
    print("runtime",info['integrity'],info["bytes"],"bytes")
usage=resource.getrusage(resource.RUSAGE_CHILDREN)
print("Max child RSS",usage.ru_maxrss, "bytes" if platform.system()=="Darwin" else "KiB")
print("Child CPU seconds total %.3f user / %.3f system" % (usage.ru_utime,usage.ru_stime))
