package sample

fun normalizeName(input: String?): Int {
    return requireNotNull(input) { "input must not be null" }.length
}
