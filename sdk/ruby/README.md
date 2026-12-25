# ZuNet Ruby SDK
Ruby 3.1+. Build locally: gem build zunet.gemspec, then gem install --local zunet-0.1.0.gem.
From repository root: ruby sdk/ruby/examples/app.rb public
Serve public with Python ZNP v1 or the Rust node (cargo run -- public identity.key).
The Ruby client supports Python ZNP v1 only. The builder generates static files, not live server routes. Ruby-to-Rust RPC and dynamic handlers are future work. No gem has been published to RubyGems.
