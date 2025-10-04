## Dev (watch)
<!-- ref -->
https://www.youtube.com/watch?v=XZtlD_m59sM&list=PL7r-PXl6ZPcCIOFaL7nVHXZvBmHNhrh_Q&index=3
<!-- dev -->
-q is for quiet
-c is for clear
-w is for watch [dir]
-x is for execute
```sh
# run the server
cargo watch -q -c -w crates/services/web-server/src/ -w crates/libs/ -w .cargo/ -x "run -p web-server"

# run test requests
cargo watch -q -c -w crates/services/web-server/examples/ -x "run -p web-server --example quick_dev"
```

## Starting the dev DB
```sh
# Start postgresql server docker image:
sudo docker run -d --rm --name pg -p 5432:5432 \
    -e POSTGRES_PASSWORD=welcome \
    postgres:17

# (optional) To have a psql terminal on pg.
docker exec -it -u postgres pg psql
```


## Unit Test (watch)
```sh
cargo watch -q -c -x "test -- --nocapture"

# Specific test with filter example.
cargo watch -q -c -x "test -p lib-core model::task::tests::test_create -- --nocapture"
```
