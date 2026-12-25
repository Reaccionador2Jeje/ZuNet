require "socket"
module ZuNet
  class NativeClient
    def initialize(socket: ENV.fetch("ZUNET_SOCKET","zunet.sock"))
      @socket = socket
    end
    def get(url)
      request("GET #{url}")
    end
    def register(name, peer)
      request("REGISTER #{name} #{peer}")
    end
    private
    def request(command)
      raise ArgumentError,"command too long" if command.bytesize > 4096
      UNIXSocket.open(@socket) do |s|
        s.write([command.bytesize].pack("N")+command)
        header=s.read(5)
        raise IOError,"incomplete response" unless header && header.bytesize==5
        status,n=header.unpack("CN")
        raise IOError,"oversized response" if n>1024*1024
        data=s.read(n)
        raise IOError,"incomplete payload" unless data && data.bytesize==n
        raise IOError,data unless status==0
        data
      end
    end
  end
end
