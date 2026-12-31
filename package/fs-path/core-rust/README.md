# monochromatic-fs-path

Status:
unapproved and non-final.
A Pi run started this crate on 2026-12-30 and its first commit carries the Node-answer tests with placeholder bodies;
what is open is the implementation and the checks listed below.

The POSIX path rules of Node's `path.posix`,
as a Rust library:
`normalize`,
`join`,
`resolve` and `relative`,
on text and on bytes.
Rust's `Path` keeps `..` and drops a trailing slash that Node keeps,
so every Rust program here that reproduces a TypeScript path helper asks this crate.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift,
and this crate stays off the registry until the owner registers it.

## What it holds

Its one source folder is `src/`,
and each file states one rule:

- `normalize.rs`:
  `path.posix.normalize` on text and on bytes:
  repeated `/` collapse,
  `.` segments vanish,
  `..` removes the segment before it,
  leading `..` of a relative path stays,
  and one trailing slash stays when the input had one.
- `join.rs`:
  `path.posix.join` over parts:
  empty parts are skipped,
  an all-empty call answers `.`,
  and the joined text runs the normalize rule.
- `resolve.rs`:
  `path.posix.resolve` against an explicit working directory:
  an absolute path replaces the working directory,
  and a trailing slash is removed except at the root.
- `relative.rs`:
  `path.posix.relative` between two paths of the same kind:
  equal paths answer empty text.

## Answers from Node

The tests pin answers taken from a real Node run.
Node.js v26.15.1 printed these on 2026-12-30 with:

```sh
node --eval 'const p=require("node:path").posix; const out={normalize:{},join:{},resolve:{},relative:{}}; for (const s of ["","/","//a","a/..","../a","/../a","a//b/","a/b/","./","/a/./","a/../../b","/../..","a/ÿ/../b","/ÿ//c/","a/."]) out.normalize[s]=p.normalize(s); for (const parts of [[],[""],["",""],["a","b/"],["/logs","../x"],["a//b/"],["/","..","a"],["a",".."],["/logs/","x"],["a","","b"],["a","b",""]]) out.join[JSON.stringify(parts)]=p.join(...parts); for (const [cwd,path] of [["/foo",""],["/foo","/"],["/foo","//a"],["/foo","a/.."],["/foo","../a"],["/foo","/../a"],["/foo","a//b/"],["/foo/",""],["/foo/","a"],["/","../a"],["/","a/.."],["/foo",".."],["/foo","."]]) out.resolve[cwd+" + "+JSON.stringify(path)]=p.resolve(cwd,path); for (const [a,b] of [["/a/b","/a/b/c"],["/a/b/c","/a/b"],["/a","/a"],["a/b","a/b/c"],["/a/b","/a/c"],["a","b"],["/a/b/","/a/b"],["a/../b","b"]]) out.relative[a+" -> "+b]=p.relative(a,b); console.log(JSON.stringify(out,null,1)); try{p.normalize(Buffer.from([0x61,0x2f,0xff]))}catch(e){console.log("buffer",e.code)}'
```

- `normalize("")` is `.`,
  `normalize("/")` is `/`,
  `normalize("//a")` is `/a`,
  `normalize("a/..")` is `.`,
  `normalize("../a")` is `../a`,
  `normalize("/../a")` is `/a`,
  `normalize("a//b/")` is `a/b/`,
  and `normalize("a/b/")` is `a/b/`.
- `join([])` is `.`,
  `join("/logs", "../x")` is `/x`,
  `join("a", "b/")` is `a/b/`,
  and `join("a", "b", "")` is `a/b`.
- `resolve("/foo", "")` is `/foo`,
  `resolve("/foo", "a//b/")` is `/foo/a/b`,
  `resolve("/foo", "/../a")` is `/a`,
  and `resolve("/foo/", "a")` is `/foo/a`.
- `relative("/a/b", "/a/c")` is `../c`,
  `relative("/a", "/a")` is empty text,
  and `relative("a", "b")` is `../b`.
- Node refuses a `Buffer` in `path.posix.normalize` with `ERR_INVALID_ARG_TYPE`,
  and its string answer for `normalize("/ÿ//c/")` is `/ÿ/c/`.
  The byte functions keep every non-separator byte of a name that is not valid UTF-8,
  so `normalize_bytes(b"/\xff//c/")` is `b"/\xff/c/"`.

## Standing alone

The crate uses only the standard library.
`cargo tree --depth 1` lists no dependency.
