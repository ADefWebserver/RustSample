#:package Aspire.Hosting.AppHost@17.0.2
#:package Aspire.Hosting.Dotnet@17.0.2
#:package Aspire.Hosting.Rust@17.0.2-preview.1.26615.6

var builder = DistributedApplication.CreateBuilder(args);

builder.AddRustApp("rust-sample", ".");

builder.Build().Run();