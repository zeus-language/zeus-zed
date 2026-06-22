; -- Keywords
[
  "return"
  "let"
  "mut"
  "use"
  "in"
  "struct"
  "as"
  "extern"
  "enum"
  "pub"
  "defer"
  "type"
  "interface"
  "implements"
] @keyword
"#else" @keyword
"#endif" @keyword
"#if" @keyword
; -- Punctuation & operators

"(" @punctuation.bracket
")" @punctuation.bracket
"[" @punctuation.bracket
"]" @punctuation.bracket
"{" @punctuation.bracket
"}" @punctuation.bracket

[
	";"
	","
	":"
	"::"
	".."
] @punctuation.delimiter


(primitive_type) @type.builtin
(type) @type
;(return_type) @type
(function_definition
  name: (identifier) @function.method)
(call_expression
  function: (identifier) @function.method)

(identifier) @variable
(variable_declaration (identifier) @variable)
(parameter (identifier) @variable)

; -- Builtin constants

((identifier) @constant
 (#match? @constant "^[A-Z][A-Z\\d_]+$'"))
(call_expression
  function: (identifier) @function)

; arguably a constant, but we highlight it as a keyword
"fn" @keyword.function


[
  "if"
  "else"
  "match"
;  "switch"
] @keyword.conditional

[
  "for"
  "while"
  "break"
  "continue"
] @keyword.repeat



; -- Literals

(number)   @number
(string_literal)   @string
(char_literal)     @string
; -- Comments
(line_comment) @comment
(block_comment) @comment
;(pp)              @keyword

[
  (true)
  (false)
] @boolean

(null) @constant.builtin
; -- Type usage
"*" @operator
"&" @operator
"not" @operator
;(type) @type
;(return_type) @type
(annotation_identifier) @attribute

; -- Constant usage

;[
;	(caseLabel)
;	(label)
;] @constant;
