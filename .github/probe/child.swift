// Temporary (#1758): the program the app starts, signed as kitokey-capture is. A bookmark given is resolved first.
import Foundation

let arguments = CommandLine.arguments
var note = ""
if arguments.count > 3, let data = Data(base64Encoded: arguments[3]) {
    var stale = false
    if let url = try? URL(resolvingBookmarkData: data, options: [], relativeTo: nil, bookmarkDataIsStale: &stale) {
        note = ", bookmark resolved, access \(url.startAccessingSecurityScopedResource())"
    } else if let url = try? URL(resolvingBookmarkData: data, options: .withSecurityScope, relativeTo: nil, bookmarkDataIsStale: &stale) {
        note = ", scoped bookmark resolved, access \(url.startAccessingSecurityScopedResource())"
    } else { note = ", bookmark not resolved" }
}
let fd = open(arguments[1] + "/" + arguments[2], O_CREAT | O_WRONLY | O_TRUNC, 0o644)
print(fd < 0 ? "refused (\(String(cString: strerror(errno))))\(note)" : "written\(note)")
