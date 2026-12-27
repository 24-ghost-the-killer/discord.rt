# A bot that is always on

`./run.sh` runs the bot in a terminal, and it stops when that closes. **Always on the user's own computer** works with `./run.sh always`, as long as the computer and Docker are on. It starts the bot again after a crash, 10 times at most, since Discord allows a bot only 1000 logins a day. `docker logs --follow NAME` shows what it writes, and `docker stop NAME` ends it.

## On a server

It has to be **x86-64 Linux** (`uname -m` says `x86_64`), and cheap ones with ARM don't work. It needs Docker, and neither the compiler nor the project: building takes a lot of memory, so build at home and copy the program.

1. At home: `./run.sh build`. The program is `build/NAME`.
2. Copy `build/NAME` and this `Dockerfile` into a folder on the server, such as with `scp`:

   ```dockerfile
   FROM debian:trixie-slim
   RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
   COPY NAME /bot
   CMD ["/bot"]
   ```

3. Make the file `.env` there with the token, and `chmod 600 .env`. The user does this themselves.
4. In that folder on the server:

   ```sh
   mkdir -p data
   docker build -t NAME .
   docker run --detach --init --name NAME --restart on-failure:10 --ulimit core=0 --memory 512m \
     --user "$(id -u):$(id -g)" --env-file .env -v "$PWD/data:/data" NAME
   docker logs --follow NAME
   ```

For a new version: build and copy, then `docker build` again, `docker rm -f NAME`, and `docker run` as before. What the bot keeps is in `data`, so make a copy of that folder now and then.

**The same bot must not run in two places at once**, or it answers everything twice. So stop it at home first.

`docs/HOSTING.md` of the library has more, also a way without Docker.
