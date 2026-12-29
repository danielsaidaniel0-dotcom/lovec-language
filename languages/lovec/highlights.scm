; Function declarations
(function_definition
  name: (identifier) @function)

; Function calls
(call_expression
  function: (identifier) @function)

; Parameters
(parameter
  name: (identifier) @variable.parameter)

; Variable declarations
(variable_declaration
  name: (identifier) @variable)

; Types
(type_identifier) @type

; Keywords
[
  "love_fn"
  "love_use"
  "love_say"
  "love_read"
  "love_return"
  "love_while"
  "love_for"
  "love_break"
  "love_continue"
  "otherwise"
  "end"
  "in"
] @keyword

; Boolean values
(boolean) @boolean

; Literals
(integer) @number
(float) @number
(string) @string
(escape_sequence) @string.escape

; Comments
(comment) @comment

; Operators
[
  ":="
  "="
  "->"
  "?"
  "+"
  "-"
  "*"
  "/"
  "%"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "!"
] @operator

; Punctuation
[
  "("
  ")"
  "["
  "]"
] @punctuation.bracket

[
  ","
  ":"
] @punctuation.delimiter
