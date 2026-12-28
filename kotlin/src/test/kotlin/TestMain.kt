import com.ricemath.sections.kotlin.Measured
import com.ricemath.sections.kotlin.Part
import com.ricemath.sections.kotlin.Sections
import com.ricemath.sections.kotlin.SectionsException
import com.ricemath.sections.kotlin.UncertainResult
import java.io.File
import java.lang.reflect.InvocationTargetException
import kotlin.math.abs
import kotlin.math.sqrt

/** The names of the functions that the replay called, to report the others. */
val replayed = mutableSetOf<String>()

fun ensure(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

fun camel(text: String): String {
    val out = StringBuilder()
    var upper = false
    for (c in text) {
        if (c == '_') upper = true else { out.append(if (upper) c.uppercaseChar() else c); upper = false }
    }
    return out.toString()
}

fun hexNumber(hex: String): Double = Double.fromBits(java.lang.Long.parseUnsignedLong(hex, 16))

fun floats(input: DoubleArray): FloatArray = FloatArray(input.size) { input[it].toFloat() }

fun scalar(input: Double, f32: Boolean): Any = if (f32) input.toFloat() else input

fun typeOf(a: Any): Class<*> = when (a) {
    is Float -> java.lang.Float.TYPE
    is Double -> java.lang.Double.TYPE
    is Int -> Integer.TYPE
    else -> a.javaClass
}

/** Call the Kotlin function with this name by reflection; an error of the library is rethrown. */
fun callNamed(name: String, args: List<Any>): Any {
    val method = Sections::class.java.getMethod(name, *args.map { typeOf(it) }.toTypedArray())
    replayed.add(name)
    try {
        return method.invoke(null, *args.toTypedArray())
    } catch (failure: InvocationTargetException) {
        throw failure.cause ?: failure
    }
}

fun invoke(item: String, input: DoubleArray, f32: Boolean): Any {
    val args = mutableListOf<Any>()
    when (item) {
        "polygon", "polygon_plastic", "torsion_thin_wall_open_approx" ->
            args.add(if (f32) floats(input) else input)
        "torsion_thin_wall_closed" -> {
            args.add(scalar(input[0], f32))
            val rest = input.copyOfRange(1, input.size)
            args.add(if (f32) floats(rest) else rest)
        }
        "composite" -> {
            ensure(input.size % 11 == 0, "part framing")
            val count = input.size / 11
            if (f32) {
                args.add(Array(count) { i ->
                    val j = i * 11
                    Sections.partF32(input[j].toInt(), floats(input.copyOfRange(j + 1, j + 7)),
                        input[j + 7].toFloat(), input[j + 8].toFloat(), input[j + 9].toFloat(), input[j + 10].toFloat())
                })
            } else {
                args.add(Array<Part>(count) { i ->
                    val j = i * 11
                    Sections.part(input[j].toInt(), input.copyOfRange(j + 1, j + 7),
                        dx = input[j + 7], dy = input[j + 8], angle = input[j + 9], weight = input[j + 10])
                })
            }
        }
        else -> for (i in input.indices) {
            if (item == "regular_polygon" && i == 0) args.add(input[i].toInt()) else args.add(scalar(input[i], f32))
        }
    }
    return callNamed(camel(item), args)
}

fun components(result: Any): List<Double> {
    if (result is Number) return listOf(result.toDouble())
    return result.javaClass.recordComponents.map { (it.accessor.invoke(result) as Number).toDouble() }
}

fun sameBits(a: Double, b: Double): Boolean = (a.isNaN() && b.isNaN()) || a.toRawBits() == b.toRawBits()

/** Read the names of the C functions from the headers, and look for a call or a reason for each. */
fun coverage() {
    val header = File("capi/include").listFiles { f -> f.name.endsWith(".h") }!!.sortedBy { it.name }
    val names = header.flatMap { Regex("""\b(rm_sections_\w+)\s*\(""").findAll(it.readText()).map { m -> m.groupValues[1] }.toList() }
        .toSortedSet()
    ensure(names.isNotEmpty(), "coverage found no function name in the C headers")
    val wrapper = File("kotlin/src/main/kotlin/com/ricemath/sections/kotlin").listFiles()!!
        .filter { it.name.endsWith(".kt") }.joinToString("\n") { it.readText() }
    val reasons = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        ensure(cells.size == 2 && cells[1].isNotBlank(), "bad line in not-in-this-package.tsv: $it")
        cells[0] to cells[1]
    }
    val missing = names.filter { !Regex("""\b$it\b""").containsMatchIn(wrapper) && it !in reasons }
    ensure(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: ${missing.joinToString(", ")}")
    val stale = reasons.keys.filter { it !in names }
    ensure(stale.isEmpty(), "not-in-this-package.tsv names no C function: ${stale.joinToString(", ")}")
    val both = reasons.keys.filter { Regex("""\b$it\b""").containsMatchIn(wrapper) }
    ensure(both.isEmpty(), "in the wrapper and in not-in-this-package.tsv: ${both.joinToString(", ")}")
    println("coverage: ${names.size} C functions, ${reasons.size} listed as not in this package")
}

fun replayFixtures(path: String) {
    var rows = 0
    var ended = false
    for (line in File(path).readLines()) {
        ensure(!ended, "data after END")
        if (line.startsWith("END ")) {
            ensure(rows == line.substring(4).toInt(), "END count")
            ended = true
            continue
        }
        val row = line.split("\t")
        ensure(row.size == 8 && row[0] == "R", "invalid record")
        val f32 = row[1] == "f32"
        ensure(f32 || row[1] == "f64", "invalid precision")
        val input = if (row[4] == "-") DoubleArray(0) else row[4].split(",").map { hexNumber(it) }.toDoubleArray()
        val status = row[5].toInt()
        try {
            val values = components(invoke(row[2], input, f32))
            ensure(status == 0, "expected error $line")
            val bits = row[6].split(",")
            ensure(values.size == bits.size, "result width: $line")
            for (i in bits.indices) {
                ensure(sameBits(values[i], hexNumber(bits[i])), "${row[1]} ${row[2]} ${row[3]} field $i: ${values[i]}")
            }
        } catch (error: SectionsException) {
            ensure(status != 0 && error.kind.ordinal == status, "wrong error $line $error")
            if (status == 1 || status == 4) ensure(error.field == row[7], "wrong field $line")
            ensure(row[6] == "-", "error on success row $line")
        }
        rows++
    }
    ensure(ended && rows > 0, "replay read no rows")
    println("replay: $rows rows, identical native bits")
}

fun compareExtra(result: Any, line: String) {
    val actual = components(result)
    val fields = line.split(" ")
    ensure(actual.size == fields.size - 1, line)
    for (i in actual.indices) {
        val expected = fields[i + 1].replace("nan", "NaN").toDouble()
        ensure(actual[i].toRawBits() == expected.toRawBits(), "${fields[0]} field $i: ${actual[i]} != $expected")
    }
}

fun formedReferences() {
    var count = 0
    for (file in listOf("fillets", "tapered")) {
        for (line in File("tests/data/$file.tsv").readLines()) {
            if (line.isEmpty() || line.startsWith("#")) continue
            val f = line.split(Regex("\\s+"))
            val single = f[0] == "f32"
            val angle = f[1] == "angle"
            val name = if (file == "fillets") f[1] + "Filleted" else if (f[1] == "i") "iShapeSymmetricTapered" else "channelTapered"
            val indices = if (angle) listOf(4, 3, 5, 7) else listOf(3, 4, 5, 6, 7)
            val args: MutableList<Any> = indices.map { if (single) f[it].toFloat() else f[it].toDouble() }.toMutableList()
            val got = components(callNamed(name, args)).take(6)
            val eps = Math.scalb(1.0, if (single) -23 else -52)
            for (i in 0 until 6) {
                val expected = f[8 + i].toDouble()
                val scale = if (i == 5) got[3] + got[4] else abs(expected)
                ensure(abs(got[i] - expected) <= 128 * eps * scale, "$name ${f[2]} field $i")
            }
            args[args.size - 1] = if (single) -1.0f else -1.0
            var rejected = false
            try { callNamed(name, args) } catch (e: RuntimeException) { rejected = true }
            ensure(rejected, "negative radius or slope accepted")
            count++
        }
    }
    ensure(count > 0, "no formed reference rows")
}

fun extras(path: String) {
    formedReferences()
    val lines = File(path).readLines()
    var row = 0
    val triangles = longArrayOf(0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4, 3, 4, 7, 3, 7, 6, 4, 5, 8, 4, 8, 7)
    val nodes = doubleArrayOf(0.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 0.5, 1.0, 0.5, 2.0, 0.5, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0)
    val nodesF = floats(nodes)
    compareExtra(callNamed("hollowRectangleRounded", listOf(5.0, 8.0, 0.3, 0.6)), lines[row++])
    compareExtra(callNamed("iShapeSymmetricFilleted", listOf(10.0, 6.0, 0.8, 0.4, 0.2)), lines[row++])
    compareExtra(callNamed("channelFilleted", listOf(10.0, 4.0, 1.0, 1.0, 0.25)), lines[row++])
    compareExtra(callNamed("teeFilleted", listOf(10.0, 4.0, 1.0, 2.0, 0.25)), lines[row++])
    compareExtra(callNamed("angleFilleted", listOf(4.0, 3.0, 1.0, 0.25)), lines[row++])
    compareExtra(callNamed("iShapeSymmetricTapered", listOf(10.0, 6.0, 1.0, 0.5, 0.1)), lines[row++])
    compareExtra(callNamed("channelTapered", listOf(10.0, 4.0, 1.0, 1.0, 0.1)), lines[row++])
    compareExtra(Sections.shift(4.0, 2.0, 0.3, 5.0, 2.0, 3.0), lines[row++])
    compareExtra(Sections.rotate(4.0, 2.0, 0.3, 0.7), lines[row++])
    compareExtra(Sections.principal(4.0, 2.0, 0.3), lines[row++])
    compareExtra(Sections.femTorsionConstant(nodes, triangles), lines[row++])
    compareExtra(Sections.femWarpingConstant(nodes, triangles), lines[row++])
    compareExtra(Sections.femShearCentre(nodes, triangles), lines[row++])
    compareExtra(Sections.femShearAreasPilkey(nodes, triangles, 0.3), lines[row++])
    compareExtra(Sections.femShearAreasCowper(nodes, triangles, 0.3), lines[row++])
    compareExtra(callNamed("hollowRectangleRounded", listOf(5.0f, 8.0f, 0.3f, 0.6f)), lines[row++])
    compareExtra(callNamed("iShapeSymmetricFilleted", listOf(10.0f, 6.0f, 0.8f, 0.4f, 0.2f)), lines[row++])
    compareExtra(callNamed("channelFilleted", listOf(10.0f, 4.0f, 1.0f, 1.0f, 0.25f)), lines[row++])
    compareExtra(callNamed("teeFilleted", listOf(10.0f, 4.0f, 1.0f, 2.0f, 0.25f)), lines[row++])
    compareExtra(callNamed("angleFilleted", listOf(4.0f, 3.0f, 1.0f, 0.25f)), lines[row++])
    compareExtra(callNamed("iShapeSymmetricTapered", listOf(10.0f, 6.0f, 1.0f, 0.5f, 0.1f)), lines[row++])
    compareExtra(callNamed("channelTapered", listOf(10.0f, 4.0f, 1.0f, 1.0f, 0.1f)), lines[row++])
    compareExtra(Sections.shift(4.0f, 2.0f, 0.3f, 5.0f, 2.0f, 3.0f), lines[row++])
    compareExtra(Sections.rotate(4.0f, 2.0f, 0.3f, 0.7f), lines[row++])
    compareExtra(Sections.principal(4.0f, 2.0f, 0.3f), lines[row++])
    compareExtra(Sections.femTorsionConstant(nodesF, triangles), lines[row++])
    compareExtra(Sections.femWarpingConstant(nodesF, triangles), lines[row++])
    compareExtra(Sections.femShearCentre(nodesF, triangles), lines[row++])
    compareExtra(Sections.femShearAreasPilkey(nodesF, triangles, 0.3f), lines[row++])
    compareExtra(Sections.femShearAreasCowper(nodesF, triangles, 0.3f), lines[row++])
    ensure(row == lines.size, "extra C result rows")
    for (name in listOf("shift", "rotate", "principal", "femTorsionConstant", "femWarpingConstant",
        "femShearCentre", "femShearAreasPilkey", "femShearAreasCowper")) replayed.add(name)
    println("extras: $row native comparisons")
}

fun parse(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

fun uncertainCall(name: String, output: String, v: DoubleArray): UncertainResult {
    val m = v.map { Measured(it, 1.0) }
    if (name == "shift" || name == "rotate") {
        val r = if (name == "shift") Sections.shift(m[0], m[1], m[2], m[3], m[4], m[5])
        else Sections.rotate(m[0], m[1], m[2], m[3])
        return if (output == "ixx") r.ixx() else if (output == "iyy") r.iyy() else r.ixy()
    }
    return when (name) {
        "torsion_circle" -> Sections.torsionCircle(m[0])
        "torsion_hollow_circle" -> Sections.torsionHollowCircle(m[0], m[1])
        "torsion_ellipse" -> Sections.torsionEllipse(m[0], m[1])
        "torsion_equilateral_triangle" -> Sections.torsionEquilateralTriangle(m[0])
        "torsion_rectangle" -> Sections.torsionRectangle(m[0], m[1])
        else -> throw AssertionError("unknown function $name")
    }.also { replayed.add(camel(name)) }
}

fun uncertainReference(path: String) {
    var count = 0
    for (line in File(path).readLines()) {
        if (line.isEmpty() || line.startsWith("#")) continue
        val f = line.split("\t")
        val expected = parse(f[3])
        val r = uncertainCall(f[0], f[1], parse(f[2]))
        val g = r.gradient()
        ensure(g.size == expected.size, line)
        var sum = 0.0
        for (i in g.indices) {
            ensure(abs(g[i] - expected[i]) <= 1e-9 * maxOf(abs(expected[i]), 1e-300), "${f[0]} ${f[1]} gradient $i")
            sum += expected[i] * expected[i]
        }
        ensure(abs(r.stdDev() - sqrt(sum)) <= 1e-9 * sqrt(sum) + 1e-300, "${f[0]} std_dev")
        count++
    }
    ensure(count > 0, "no uncertain reference rows")
    println("uncertain reference: $count rows")
}

fun replay(args: List<String>) {
    ensure(args.size == 3, "replay needs: fixture results, extra results, uncertain reference")
    replayFixtures(args[0])
    extras(args[1])
    uncertainReference(args[2])
    val all = File("kotlin/src/main/kotlin/com/ricemath/sections/kotlin/Sections.kt").readLines()
        .mapNotNull { Regex("""^    fun (\w+)\(""").find(it)?.groupValues?.get(1) }.toSortedSet()
    for (name in all.filter { it !in replayed }) {
        println("no replay data: $name (the replay data has no row for this function)")
    }
}

inline fun <reified E : Throwable> fails(message: String, action: () -> Unit): E {
    try { action() } catch (e: Throwable) {
        if (e is E) return e
        throw AssertionError("$message: wrong exception $e")
    }
    throw AssertionError(message)
}

fun errors() {
    val e = fails<SectionsException>("invalid input accepted") { Sections.rectangle(-1.0, 2.0) }
    ensure(e.kind == SectionsException.Kind.INVALID_INPUT && e.field == "width", "kind/field")
    ensure(e.reason == "must be finite and greater than 0" && e.argumentPosition() == 0, "reason/position")
    ensure(e.message!!.contains("INVALID_INPUT") && e.message!!.contains("width"), "message")
    val p = fails<SectionsException>("empty polygon accepted") { Sections.polygon(DoubleArray(0)) }
    ensure(p.kind == SectionsException.Kind.TOO_FEW_VERTICES && (p.set and 2) != 0 && p.found == 0L, "count detail")
    val q = fails<IllegalArgumentException>("odd slice accepted") { Sections.polygon(floatArrayOf(0f, 1f, 2f)) }
    ensure(q.message!!.contains("groups"), "slice message")
    ensure(Sections.rectangle(2.0, 3.0).area == 6.0, "process must continue")
    ensure(Sections.errorKind(257) == SectionsException.Kind.INVALID_INPUT, "error decoder")
    ensure(Sections.errorKindName(257) == "invalid_input" && Sections.statusName(0) == "ok", "status names")
    ensure(Sections.version().isNotBlank(), "version")
    for (bad in doubleArrayOf(-1.0, Double.POSITIVE_INFINITY, Double.NaN)) {
        val s = fails<SectionsException>("bad std dev accepted") { Measured(1.0, bad) }
        ensure(s.kind == SectionsException.Kind.BAD_STD_DEV && s.message!!.contains("std_dev"), "std_dev $bad")
    }
    val d = fails<SectionsException>("nominal outside range") { Sections.torsionCircle(Measured(-1.0, 0.1)) }
    ensure(d.kind == SectionsException.Kind.INVALID_INPUT && d.field == "diameter", "nominal outside range")
    val l = fails<IllegalArgumentException>("array length check") {
        Sections.torsionCirclePropagate(doubleArrayOf(1.0, 2.0), doubleArrayOf(0.1, 0.1))
    }
    ensure(l.message!!.contains("torsion_circle"), "length message")
    val near = Sections.torsionCircle(Measured(1.0, 0.6))
    ensure(near.warnings().size == 1 && near.warnings()[0].contains("diameter"), "near_limit names the input")
    ensure(near.isAvailable && near.stdDev().isFinite(), "full result")
    ensure(Sections.torsionCircle(Measured(10.0, 0.1)).warnings().isEmpty(), "no warning far from the limit")
    val corr = arrayOf(doubleArrayOf(1.0, 0.5), doubleArrayOf(0.5, 1.0))
    val linked = Sections.torsionRectanglePropagate(doubleArrayOf(6.0, 4.0), doubleArrayOf(0.1, 0.1), corr)
    val free = Sections.torsionRectanglePropagate(doubleArrayOf(6.0, 4.0), doubleArrayOf(0.1, 0.1))
    val g = free.gradient()
    val expected = sqrt(0.01 * (g[0] * g[0] + g[1] * g[1] + 2 * 0.5 * g[0] * g[1]))
    ensure(abs(linked.stdDev() - expected) <= 1e-12 * expected, "correlation")
    val plain = Sections.torsionCircle(10.0)
    ensure(sameBits(Sections.torsionCircle(Measured(10.0, 0.0)).value(), plain), "uncertain value has the plain bits")
    println("errors: copied diagnostics, warnings and recovery")
}

fun page() {
    val text = File("kotlin/README.md").readText()
    ensure(!text.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    val begin = text.indexOf("<!-- functions:begin")
    val end = text.indexOf("<!-- functions:end -->")
    ensure(begin in 0 until end, "function markers")
    val table = text.substring(begin, end)
    val names = File("kotlin/src/main/kotlin/com/ricemath/sections/kotlin/Sections.kt").readLines()
        .mapNotNull { Regex("""^    fun (\w+)\(""").find(it)?.groupValues?.get(1) }
        .map { it.removeSuffix("Propagate") }.toSortedSet()
    ensure(names.isNotEmpty(), "no function in the wrapper")
    val missing = names.filter { !table.contains("| `$it` |") }
    ensure(missing.isEmpty(), "functions with no line in the table: ${missing.joinToString(", ")}")
    ensure(Regex("(?s)## Example\\n\\n```kotlin\\n.*?```\\n\\nOutput:\\n\\n```text\\n.*?```").containsMatchIn(text),
        "the example and its output")
    ensure(text.contains("\n## Release notes"), "release notes")
    println("page: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    ensure(args.isNotEmpty(), "usage: TestMain coverage|replay|errors|page")
    when (args[0]) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> throw AssertionError("unknown test ${args[0]}")
    }
}
