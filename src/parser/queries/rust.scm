(struct_item
  name: (type_identifier) @struct)

(enum_item
  name: (type_identifier) @enum)

(trait_item
  name: (type_identifier) @trait)

(function_item
  name: (identifier) @function)

(impl_item
  body: (declaration_list
          (function_item
            name: (identifier) @method)))