import CRiceMathSections

/// The kind of an error. The raw value is the kind number of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case tooFewVertices = 2
    case zeroArea = 3
    case outOfRange = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7
    case badStdDev = 8
    case badCorrelation = 9
    case unavailable = 10
}

/// The error of a calculation. Read `kind` first.
public struct SectionsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The whole code of the C library: kind + 256 * (position + 1).
    public let code: Int32
    /// The position of the C argument, or nil when the error has none.
    public let position: Int?
    /// The name of the input or the result that failed.
    public let field: String
    /// The reason, in words.
    public let reason: String
    /// The bits of the detail record that are set.
    public let set: UInt32
    /// The expected count.
    public let expected: UInt64
    /// The count that was found.
    public let found: UInt64
    /// The index of the failing element.
    public let index: UInt64
    /// The expected value.
    public let expectedValue: Double
    /// The value that was found.
    public let foundValue: Double

    public var description: String {
        "\(kind) on \(field.isEmpty ? "(none)" : field): \(reason)"
    }

    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        self.code = kind.rawValue
        self.position = nil
        self.field = field
        self.reason = reason
        self.set = 0
        self.expected = 0
        self.found = 0
        self.index = 0
        self.expectedValue = 0
        self.foundValue = 0
    }

    init(code: Int32, detail: rm_sections_error_detail) {
        let number = rm_sections_error_kind(code)
        self.kind = ErrorKind(rawValue: number) ?? .unknownError
        self.code = code
        self.position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        self.field = withUnsafeBytes(of: detail.field) { text(of: $0) }
        self.reason = withUnsafeBytes(of: detail.reason) { text(of: $0) }
        self.set = detail.set
        self.expected = detail.expected
        self.found = detail.found
        self.index = detail.index
        self.expectedValue = detail.expected_value
        self.foundValue = detail.found_value
    }
}

private func text(of bytes: UnsafeRawBufferPointer) -> String {
    let end = bytes.firstIndex(of: 0) ?? bytes.count
    return String(decoding: bytes[..<end], as: UTF8.self)
}

/// Turn a C status code into an error. A code of 0 gives no error.
func check(_ code: Int32, _ detail: rm_sections_error_detail) throws {
    if code != 0 { throw SectionsError(code: code, detail: detail) }
}

/// Give the number of groups in an array, or throw when the length is not a multiple.
func groupCount(_ length: Int, _ size: Int, _ name: String) throws -> Int {
    if length % size != 0 {
        let reason = "length must be a multiple of \(size)"
        throw SectionsError(kind: .invalidInput, field: name, reason: reason)
    }
    return length / size
}

/// Check the lengths of the arrays of a propagate call.
func checkPropagate(_ lengths: (Int, Int, Int?), inputs: Int, _ name: String) throws {
    if lengths.0 != inputs || lengths.1 != inputs {
        let reason = "value and stdDev must each have \(inputs) elements"
        throw SectionsError(kind: .invalidInput, field: name, reason: reason)
    }
    if let corr = lengths.2, corr != inputs * inputs {
        let reason = "corr must have \(inputs * inputs) elements"
        throw SectionsError(kind: .badCorrelation, field: name, reason: reason)
    }
}

/// A measured number: a value and its standard deviation (0 for an exact input).
public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A measured number of the float calls.
public struct MeasuredF32: Sendable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// An output with a standard deviation and a note. Read `note` and `warning` every time.
public struct MeasuredOut: Sendable {
    public let value: Double
    public let stdDev: Double
    /// 0: nothing to report. kind + 256 * (input position + 1) otherwise.
    public let note: Int32
    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    /// The text of the note, or nil when the note is 0.
    public var warning: String? { note == 0 ? nil : Sections.noteText(note) }
    /// True when the note says that the output has no value.
    public var isUnavailable: Bool { note & 255 == 2 }
}

/// An output of the float calls with a standard deviation and a note.
public struct MeasuredOutF32: Sendable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    public var warning: String? { note == 0 ? nil : Sections.noteText(note) }
    public var isUnavailable: Bool { note & 255 == 2 }
}

/// The result of a propagate call: one element for each output.
public struct Propagation: Sendable {
    public let value: [Double]
    public let stdDev: [Double]
    public let note: [Int32]
    /// Partial derivatives: outputs x inputs, row-major.
    public let gradient: [Double]
}

/// The result of a float propagate call.
public struct PropagationF32: Sendable {
    public let value: [Float]
    public let stdDev: [Float]
    public let note: [Int32]
    public let gradient: [Float]
}

/// One part of a composite section.
public struct Part: Sendable {
    public var shape: UInt32
    public var params: [Double]
    public var dx: Double
    public var dy: Double
    public var angle: Double
    public var weight: Double
    public init(
        shape: UInt32, params: [Double], dx: Double = 0, dy: Double = 0,
        angle: Double = 0, weight: Double = 1
    ) {
        self.shape = shape
        self.params = params
        self.dx = dx
        self.dy = dy
        self.angle = angle
        self.weight = weight
    }
    func cValue() throws -> rm_sections_part {
        if params.count > 6 {
            throw SectionsError(kind: .invalidInput, field: "params", reason: "at most 6 values")
        }
        let p = params + [Double](repeating: 0, count: 6 - params.count)
        return rm_sections_part(
            shape: shape, params: (p[0], p[1], p[2], p[3], p[4], p[5]),
            dx: dx, dy: dy, angle: angle, weight: weight)
    }
}

/// One part of a float composite section.
public struct PartF32: Sendable {
    public var shape: UInt32
    public var params: [Float]
    public var dx: Float
    public var dy: Float
    public var angle: Float
    public var weight: Float
    public init(
        shape: UInt32, params: [Float], dx: Float = 0, dy: Float = 0,
        angle: Float = 0, weight: Float = 1
    ) {
        self.shape = shape
        self.params = params
        self.dx = dx
        self.dy = dy
        self.angle = angle
        self.weight = weight
    }
    func cValue() throws -> rm_sections_part_f32 {
        if params.count > 6 {
            throw SectionsError(kind: .invalidInput, field: "params", reason: "at most 6 values")
        }
        let p = params + [Float](repeating: 0, count: 6 - params.count)
        return rm_sections_part_f32(
            shape: shape, params: (p[0], p[1], p[2], p[3], p[4], p[5]),
            dx: dx, dy: dy, angle: angle, weight: weight)
    }
}

/// The calls of ricemath-sections.
public enum Sections {
    /// The shape numbers of a composite part.
    public enum Shape {
        public static let rectangle: UInt32 = 0
        public static let circle: UInt32 = 1
        public static let hollowCircle: UInt32 = 2
        public static let hollowRectangle: UInt32 = 3
        public static let ellipse: UInt32 = 4
        public static let hollowEllipse: UInt32 = 5
        public static let triangle: UInt32 = 6
        public static let trapezoid: UInt32 = 7
        public static let regularPolygon: UInt32 = 8
        public static let circularSector: UInt32 = 9
        public static let circularSegment: UInt32 = 10
        public static let semicircle: UInt32 = 11
        public static let iShape: UInt32 = 12
        public static let iShapeSymmetric: UInt32 = 13
        public static let channel: UInt32 = 14
        public static let tee: UInt32 = 15
        public static let angle: UInt32 = 16
        public static let angleEqual: UInt32 = 17
        public static let zShape: UInt32 = 18
    }

    /// The version of the C library.
    public static func version() -> String {
        String(cString: rm_sections_version())
    }

    /// The kind of an error code.
    public static func errorKind(_ code: Int32) -> ErrorKind {
        ErrorKind(rawValue: rm_sections_error_kind(code)) ?? .unknownError
    }

    /// The name of the kind of an error code.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_sections_error_kind_name(code))
    }

    /// The name of a status code.
    public static func statusName(_ status: Int32) -> String {
        String(cString: rm_sections_status_name(status))
    }

    /// The text of a note of an uncertain result.
    public static func noteText(_ note: Int32) -> String {
        String(cString: rm_sections_note_text(note))
    }
}
