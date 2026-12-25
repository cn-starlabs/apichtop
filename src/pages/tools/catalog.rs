// Both the Leptos app and the static page builder consume this list.
// Slug, component, name, category, description, icon.
catalog! {
    "json-formatter", json_formatter::JsonFormatter, "JSON Formatter", "Developer",
    "Format, validate, and minify JSON with custom indentation.", "braces";
    "base64", base64_tool::Base64Tool, "Base64 Encode / Decode", "Converters",
    "Encode text to Base64 or decode it back to readable text.", "arrows";
    "password-generator", password_generator::PasswordGenerator, "Password Generator", "Security",
    "Generate random passwords with custom lengths and character sets.", "key";
    "subnet-calculator", subnet_calculator::SubnetCalculator, "Subnet Calculator", "Networking",
    "Calculate network addresses, host ranges, and subnet masks from CIDR.", "network";
    "regex-tester", regex_tester::RegexTester, "Regex Tester", "Developer",
    "Test regular expressions with live match highlighting.", "regex";
    "qr-generator", qr_generator::QrGenerator, "QR Code Generator", "Generators",
    "Create and download QR codes for links, text, and more.", "qr";
    "text-diff", text_diff::TextDiff, "Text Diff", "Developer",
    "Compare two texts and highlight added and removed lines.", "diff";
    "csv-to-json", csv_to_json::CsvToJson, "CSV to JSON", "Converters",
    "Turn CSV or tab-separated data into a JSON array.", "table";
    "color-converter", color_converter::ColorConverter, "Color Converter", "Converters",
    "Pick a color and copy its HEX, RGB, and HSL values.", "palette";
    "uuid-generator", uuid_generator::UuidGenerator, "UUID Generator", "Generators",
    "Generate random v4 or time-based v7 UUIDs in batches.", "fingerprint";
    "url-encode", url_encode::UrlEncode, "URL Encode / Decode", "Converters",
    "Apply or remove percent encoding for URL components.", "link";
    "hash-generator", hash_generator::HashGenerator, "Hash Generator", "Security",
    "Calculate SHA-256 and MD5 hashes of text.", "hash";
    "timestamp-converter", timestamp_converter::TimestampConverter, "Timestamp Converter", "Converters",
    "Convert Unix timestamps to dates and back.", "clock";
    "jwt-decoder", jwt_decoder::JwtDecoder, "JWT Decoder", "Security",
    "Inspect the header and payload of a JSON Web Token.", "shield";
    "transfer-time", transfer_time::TransferTime, "Transfer Time Calculator", "Networking",
    "Estimate download time from file size and connection speed.", "download";
    "ip-validator", ip_validator::IpValidator, "IP Address Validator", "Networking",
    "Validate IPv4 or IPv6 and view binary, decimal, and hex values.", "globe";
    "port-checker", port_checker::PortChecker, "Port Lookup", "Networking",
    "Look up common port numbers, services, and protocols.", "server";
    "base-converter", base_converter::BaseConverter, "Number Base Converter", "Converters",
    "Convert between binary, octal, decimal, and hexadecimal numbers.", "binary";
    "unit-converter", unit_converter::UnitConverter, "Unit Converter", "Converters",
    "Convert length, weight, and temperature measurements.", "ruler";
    "lorem-ipsum", lorem_ipsum::LoremIpsum, "Lorem Ipsum Generator", "Generators",
    "Create placeholder text for layouts and mockups.", "lines";
    "world-time", world_time::WorldTime, "World Time", "Converters",
    "Compare current times or convert a date across time zones.", "world";
    "otp-generator", otp_generator::OtpGenerator, "OTP Generator", "Security",
    "Generate TOTP and HOTP one-time passwords from a secret key.", "otp";
    "dns-lookup", dns_lookup::DnsLookup, "DNS Lookup", "Networking",
    "Resolve a domain name to IP addresses via public DNS-over-HTTPS servers.", "dns";
}
