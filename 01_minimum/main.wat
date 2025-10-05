;; A minimal component that can be run with `wasmtime run minimum.wat`
(component
    (core module $m_minimum
        (func (export "main") (result i32)
            (i32.const 0)
        )
    )
    (core instance $i_minimum (instantiate $m_minimum))
    (func $main (result (result)) (canon lift (core func $i_minimum "main")))

    (component $app
        (import "main" (func $g (result (result))))
        (export "run" (func $g))
    )

    (instance 
        (export "wasi:cli/run@0.2.0") 
        (instantiate $app
            (with "main" (func $main)))
    )
)