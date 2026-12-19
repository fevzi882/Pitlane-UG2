from pathlib import Path
counts=[]
for glob in ('src/*.rs','java/*.java'):
    lines=[line for p in Path('.').glob(glob) for line in p.read_text().splitlines() if line.strip() and not line.strip().startswith('//')]
    counts.append(len(lines))
    print(glob, len(lines))
print('Rust %.2f%%' % (100*counts[0]/sum(counts)))
