# ZNP experimental v1
TCP, 4-byte big-endian length followed by UTF-8 JSON. Request fields: version, name, path. Response: data (base64) and sha256, or error. Maximum frame 8 MiB; file 4 MiB. Direct peer addressing only. No encryption or authentication; trusted local testing only. SHA-256 is not authentication.
