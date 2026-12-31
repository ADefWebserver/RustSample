#:package Aspire.Hosting.AppHost@17.0.2
#:package Aspire.Hosting.Dotnet@17.0.2
#:package Aspire.Hosting.Rust@17.0.2-preview.1.26615.6
#:package CommunityToolkit.Aspire.Hosting.Rust.Extensions@17.0.0

var builder = DistributedApplication.CreateBuilder(args);

builder.AddRustApp("rust-sample", ".");

// Reruns the program each time its source changes. Needs Bacon (cargo install --locked bacon),
// so it only runs when you start it from the dashboard.
builder.AddBaconApp("rust-sample-watch", ".", ["--headless", "run"])
    .WithExplicitStart();

builder.Build().Run();