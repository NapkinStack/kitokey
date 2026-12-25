"""words.js from the shell's own Rust words (src/words/window/*.rs at origin/main), both languages."""
import re,json,sys,pathlib
S=pathlib.Path(sys.argv[1]); out={"fr":{},"en":{}}
def value(t):
    t=re.sub(r'\\u\{([0-9a-fA-F]+)\}',lambda m:'\\u%04x'%int(m[1],16),t)
    t=re.sub(r'\\\n\s*','',t)
    t=re.sub(r'by_system!\(\s*(.*?)\s*\)\s*$',lambda m:m[1],t,flags=re.S)
    t=t.replace("&[","[").replace("Some(","(")
    t=re.sub(r',\s*([\])])',r'\1',t).replace("(","[") if False else re.sub(r',\s*\]',']',t)
    return t
for f in sorted(S.glob("*.rs")):
    s=f.read_text(); s=re.sub(r'^\s*//.*$','',s,flags=re.M)
    for lang,name in (("en","English"),("fr","French")):
        m=re.search(r'Language::%s => Window \{'%name,s)
        if not m: continue
        i=m.end(); d=1; j=i; q=False
        while d:
            c=s[j]
            if q:
                if c=='\\': j+=1
                elif c=='"': q=False
            elif c=='"': q=True
            elif c=='{': d+=1
            elif c=='}': d-=1
            j+=1
        body=s[i:j-1]
        # split at top-level commas
        k=0; depth=0; q=False; parts=[]; start=0
        while k<len(body):
            c=body[k]
            if q:
                if c=='\\': k+=1
                elif c=='"': q=False
            elif c=='"': q=True
            elif c in '([{': depth+=1
            elif c in ')]}': depth-=1
            elif c==',' and depth==0: parts.append(body[start:k]); start=k+1
            k+=1
        parts.append(body[start:])
        for p in parts:
            m2=re.match(r'\s*([a-z_0-9]+):\s*(.*)$',p,re.S)
            if not m2 or '::window(' in m2[2]: continue
            v=value(m2[2].strip())
            try: out[lang][m2[1]]=json.loads(v)
            except Exception:
                strs=re.findall(r'"(?:[^"\\]|\\.)*"',v)
                # tuples and by_system: arrays, or the first (Linux) sentence
                if m2[2].startswith("by_system"): out[lang][m2[1]]=json.loads(strs[-1])
                else:
                    try: out[lang][m2[1]]=json.loads(re.sub(r',\s*([\]])',r'\1',re.sub(r'\)',']',re.sub(r'\((?=[^"]*")','[',v))))
                    except Exception as e: print("?",f.name,lang,m2[1],v[:80])
print({k:len(v) for k,v in out.items()})
pathlib.Path(sys.argv[2]).write_text("const WORDS="+json.dumps(out,ensure_ascii=False)+";\n")
