# Translation_Resources de prueba de la macro i18n!.

save = Save
greeting = Hello, { $name }!
files-count = { $count ->
    [one] One file
   *[other] { $count } files
}

# Mensaje vacío: la macro lo rechaza.
empty-message = { "" }

# Selector sin variante por defecto: la entrada es inválida y se descarta.
broken = { $count ->
    [one] One
}
