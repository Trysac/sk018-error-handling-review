package sample

fun parseAmount(raw: String): Int {
    try {
        return raw.toInt()
    } catch (e: Exception) {}
    return 0
}
