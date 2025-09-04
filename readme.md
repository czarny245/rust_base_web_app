<!-- ref -->
https://www.youtube.com/watch?v=XZtlD_m59sM&list=PL7r-PXl6ZPcCIOFaL7nVHXZvBmHNhrh_Q&index=3
<!-- dev -->
-q is for quiet
-c is for clear
-w is for watch [dir]
-x is for execute
```sh
# run the server
`cargo watch -q -c -w src/ -w .cargo/ -x run`

# run test requests
`cargo watch -q -c -w examples/ -x "run -p crust --example quick_dev"`

```
