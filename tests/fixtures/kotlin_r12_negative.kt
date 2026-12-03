package sample

fun parseAmount(raw: String): Result<Int> {
    return try {
        Result.success(raw.toInt())
    } catch (e: NumberFormatException) {
        Result.failure(IllegalArgumentException("invalid amount: $raw", e))
    }
}
