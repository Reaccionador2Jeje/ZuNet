require_relative "../lib/zunet"
app = ZuNet::Application.new
app.domain "atdev.zu"
app.get("/") { "<!doctype html><title>ZuNet</title><h1>ZuNet by AtDev</h1><a href='/news.html'>News</a>" }
app.get("/news.html") { "<h1>ZuNet news</h1><p>Ruby SDK is here.</p>" }
app.get("/api/status.json") { json(network: "ZuNet", status: "online") }
puts app.build(ARGV.fetch(0, "public"))
