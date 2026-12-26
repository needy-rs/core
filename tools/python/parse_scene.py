import re, sys, json, collections
def parse(path):
    txt = open(path, encoding="utf-8").read()
    docs = re.split(r"^--- !u!(\d+) &(-?\d+)( stripped)?\n", txt, flags=re.M)
    objs = {}
    for i in range(1, len(docs), 4):
        cls, fid, stripped, body = int(docs[i]), docs[i+1], docs[i+2], docs[i+3]
        objs[fid] = (cls, body, bool(stripped))
    return objs
def val(body, key, default=None):
    m = re.search(r"^  %s: (.*)$" % re.escape(key), body, re.M)
    return m.group(1).strip() if m else default
NUMBER = r"[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?"

def vec(body, key):
    m = re.search(rf"^  {re.escape(key)}: \{{x: ({NUMBER}), y: ({NUMBER})(?=[,}}])", body, re.M)
    return [float(m.group(1)), float(m.group(2))] if m else None
if __name__ == "__main__":
    objs = parse(sys.argv[1])
    cnt = collections.Counter(c for c,_,_ in objs.values())
    print("classes:", dict(cnt.most_common(12)))
    gos = {fid: b for fid,(c,b,_) in objs.items() if c == 1}
    rts = {fid: b for fid,(c,b,_) in objs.items() if c == 224}
    print(len(gos), "GameObjects;", len(rts), "RectTransforms")
