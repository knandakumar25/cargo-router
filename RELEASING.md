# Releasing version 0.1.0

Each registry needs your own account and token. A published version cannot be replaced. Check that the name is still
free first. Commit and push before releasing. Run each block from the repository root.

## Python (PyPI)

```powershell
cd Python
pip install build twine
python -m build
twine upload dist/*          # asks for a PyPI API token
```

## Node.js (npm)

```powershell
cd NodeJS
npm login
npm publish
```

## C# (NuGet)

```powershell
cd CSharp
dotnet pack CargoRouter -c Release -o dist
dotnet nuget push dist/CargoRouter.0.1.0.nupkg --source https://api.nuget.org/v3/index.json --api-key <key>
```

## Rust (crates.io)

```powershell
cd Rust
cargo login
cargo publish -p cargo-router
```

## Go

Go has no registry: the tag is the release.

```powershell
git tag Go/v0.1.0
git push origin Go/v0.1.0
```

## Java (Maven Central)

One-time setup:

1. Create an account at <https://central.sonatype.com> and verify the namespace `io.github.knandakumar25`.
2. Create a GPG key and send its public half to a key server such as `keyserver.ubuntu.com`.
3. Put a portal token in `~/.m2/settings.xml` as the server with id `central`.

Then, with `JAVA_HOME` pointing at JDK 25:

```powershell
cd Java
.\mvnw -f core/pom.xml -P release deploy
```

The upload waits in the portal until you press Publish.
