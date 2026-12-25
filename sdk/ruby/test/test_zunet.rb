require "minitest/autorun"
require "tmpdir"
require_relative "../lib/zunet"
class TestZuNet < Minitest::Test
  def test_build
    app = ZuNet::Application.new
    app.domain "atdev.zu"
    app.get("/") { "hello" }
    app.get("/api/status.json") { json(ok: true) }
    Dir.mktmpdir do |d|
      app.build(d)
      assert_equal "hello", File.read(File.join(d,"index.html"))
      assert_equal({"ok"=>true}, JSON.parse(File.read(File.join(d,"api/status.json"))))
    end
  end
  def test_invalid_route
    assert_raises(ArgumentError) { ZuNet::Application.new.get("/../secret") {} }
  end
end
