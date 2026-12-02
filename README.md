# pur

a small `cat` clone in rust. prints the contents of each file given on the command line.

## usage

```
pur file1.txt file2.txt
```

## benchmark

5 files, 136 MB each (base64 of random data), output piped to `/dev/null`, AMD Ryzen 7 5700G:

| tool | time |
| --- | --- |
| `cat` | 0.056 s |
| `pur` (release) | 0.537 s |

output is byte-identical to `cat` (same md5).

`pur` reads each whole file into memory with `fs::read` before writing it. `cat` streams in fixed-size chunks, which is why it's faster. streaming with a buffer is the next thing to try.
