Gem::Specification.new do |s|
  s.name = "zunet"
  s.version = "0.1.0"
  s.summary = "ZuNet SDK and static application builder"
  s.authors = ["AtDev"]
  s.files = Dir["lib/**/*.rb", "bin/*"]
  s.bindir = "bin"
  s.executables = ["zunet-ruby"]
  s.required_ruby_version = ">= 3.1"
end
