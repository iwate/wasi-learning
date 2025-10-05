# WASI Preview2 Learning

WASIp2そのものをより理解することを目的とし、そのためRustに頼らずにWATのみで学習を進めます。

実行ランタイムにはwasmtimeを使用します。

wasmtimeはバイナリ形式に変換せずにWATファイルのまま実行できるため非常に便利です。

```
$ wasmtime --version
wasmtime 36.0.2 (459dbfb33 2025-08-26)
```

## 参考文献

* https://nulab.com/ja/blog/nulab/webassembly-component-model-hello-world/