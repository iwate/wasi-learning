(component
  (import "wasi:cli/environment@0.2.7" (instance $i_wasi_cli_environment
    (export "get-arguments" (func (result (list string))))
  ))

  (core module $m_memory
    (memory (export "memory") 1)
    
    ;; realloc function with canonical ABI
    ;; Parameters: (original_ptr: i32, original_size: i32, alignment: i32, new_size: i32) -> i32
    (func (export "realloc") 
          (param $original_ptr i32) 
          (param $original_size i32) 
          (param $alignment i32) 
          (param $new_size i32) 
          (result i32)
      (i32.const 1024) ;; Dummy implementation, always returns 1024
    )
  )

  (core instance $i_memory (instantiate $m_memory))
  (alias core export $i_memory "memory" (core memory $_memory))

  (core func $_get_arguments (canon lower (func $i_wasi_cli_environment "get-arguments") (memory $_memory) (realloc (func $i_memory "realloc"))))
  (core instance $i_environment
    (export "lower-get-arguments" (func $_get_arguments))
  )

  (core module $m_app
    (func $get_arguments (import "environment" "lower-get-arguments") (param i32))
  ;;  (memory $memory (import "memory" "memory") 1)

    (func (export "main") (result i32)
      (call $get_arguments (i32.const 2048)) ;; argvの格納先
      
      (i32.const 0)
    )
  )

  (core instance $i_app (instantiate $m_app
    (with "environment" (instance $i_environment))
;;    (with "memory" (instance $i_memory))
  ))

  (func $main (result (result)) (canon lift (core func $i_app "main")))

  (component $app
    (import "main" (func $t_main (result (result))))
    (export "run" (func $t_main))
  )

  (instance 
    (export "wasi:cli/run@0.2.7") 
    (instantiate $app
      (with "main" (func $main)))
  )
)
