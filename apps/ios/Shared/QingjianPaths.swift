import Foundation

enum QingjianPaths {
    static let appGroup = "group.org.qingjian.ios.port"

    static func sharedRoot() throws -> URL {
        guard let root = FileManager.default.containerURL(
            forSecurityApplicationGroupIdentifier: appGroup
        ) else {
            throw PathError.sharedContainerUnavailable
        }
        return root
    }

    static func installBundledData() throws -> URL {
        let root = try sharedRoot()
        let destination = root.appending(path: "Data", directoryHint: .isDirectory)
        let source = Bundle.main.resourceURL?.appending(path: "Data", directoryHint: .isDirectory)
        guard let source, FileManager.default.fileExists(atPath: source.appending(path: "dict.qj").path) else {
            throw PathError.dictionaryMissing
        }

        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "0"
        let marker = root.appending(path: ".qingjian-data-build")
        if (try? String(contentsOf: marker, encoding: .utf8)) == build,
           FileManager.default.fileExists(atPath: destination.appending(path: "dict.qj").path) {
            return destination
        }

        let staging = root.appending(path: "Data.installing", directoryHint: .isDirectory)
        try? FileManager.default.removeItem(at: staging)
        try FileManager.default.copyItem(at: source, to: staging)
        if FileManager.default.fileExists(atPath: destination.path) {
            try FileManager.default.removeItem(at: destination)
        }
        try FileManager.default.moveItem(at: staging, to: destination)
        try build.write(to: marker, atomically: true, encoding: .utf8)
        return destination
    }

    static func userDirectory() throws -> URL {
        let directory = try sharedRoot().appending(path: "User", directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    enum PathError: LocalizedError {
        case sharedContainerUnavailable
        case dictionaryMissing

        var errorDescription: String? {
            switch self {
            case .sharedContainerUnavailable:
                "无法访问共享数据。请在系统键盘设置中开启青简键盘的“允许完全访问”。"
            case .dictionaryMissing:
                "未找到青简词库。请按本地构建说明运行数据下载步骤后再构建。"
            }
        }
    }
}
