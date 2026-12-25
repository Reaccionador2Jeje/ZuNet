require "json"
require "socket"
require "digest"
require "base64"
require "uri"
require "fileutils"
require "erb"
module ZuNet
  class Client
    def initialize(host: "127.0.0.1", port: 7070)
      @host, @port = host, port
    end
    def get(url)
      u = URI.parse(url)
      raise ArgumentError, "Expected zu:// URL" unless u.scheme == "zu" && u.host
      Socket.tcp(@host, @port, connect_timeout: 10) do |s|
        q = JSON.generate(version: 1, name: u.host, path: u.path)
        s.write([q.bytesize].pack("N") + q)
        header = s.read(4)
        raise IOError, "Incomplete header" unless header && header.bytesize == 4
        n = header.unpack1("N")
        raise IOError, "Oversized frame" if n > 8*1024*1024
        raw = s.read(n)
        raise IOError, "Incomplete frame" unless raw && raw.bytesize == n
        r = JSON.parse(raw)
        raise IOError, r["error"] if r["error"]
        data = Base64.strict_decode64(r.fetch("data"))
        raise IOError, "Checksum mismatch" unless Digest::SHA256.hexdigest(data) == r.fetch("sha256")
        data
      end
    end
  end
  class Application
    attr_reader :name
    def initialize
      @routes = {}
    end
    def domain(name)
      raise ArgumentError, "Invalid domain" unless /\A[a-z0-9-]+\.zu\z/.match?(name)
      @name = name
    end
    def get(path, &block)
      raise ArgumentError, "Invalid route" unless /\A\/(?:[a-zA-Z0-9_-]+\/)*[a-zA-Z0-9_.-]*\z/.match?(path) && !path.split("/").any? { |p| [".",".."].include?(p) }
      @routes[path] = block
    end
    def render(path, locals = {})
      ERB.new(File.read(path)).result_with_hash(locals)
    end
    def json(value)
      JSON.generate(value)
    end
    def build(directory)
      root = File.expand_path(directory)
      FileUtils.mkdir_p(root)
      root = File.realpath(root)
      @routes.each do |route, handler|
        relative = route.delete_prefix("/")
        relative += "index.html" if relative.empty? || relative.end_with?("/")
        target = File.join(root, relative)
        FileUtils.mkdir_p(File.dirname(target))
        parent = File.realpath(File.dirname(target))
        raise IOError, "Unsafe output" unless parent == root || parent.start_with?(root + File::SEPARATOR)
        raise IOError, "Symlink output" if File.symlink?(target)
        File.write(target, instance_exec(&handler).to_s)
      end
      root
    end
  end
end
