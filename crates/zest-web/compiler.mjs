// Преобразуем TSX в вызовы ZEST до удаления типов сборщиком.
export function zest(babel) {
  return {
    name: "zest-web",
    enforce: "pre",
    transform(source, id) {
      if (!id.endsWith(".tsx")) return;
      return babel.transformSync(source, {
        filename: id, configFile: false, babelrc: false, sourceMaps: true,
        parserOpts: { plugins: ["typescript", "jsx"] },
        plugins: [transform],
      });
    }
  };
}

function transform({types: t}) {
  const lazy = expr => t.arrowFunctionExpression([], expr);
  const name = node => t.isJSXMemberExpression(node)
    ? t.memberExpression(name(node.object), name(node.property))
    : t.identifier(node.name);
  const key = s => t.stringLiteral(s);
  function property(attr) {
    if (t.isJSXSpreadAttribute(attr)) return attr.argument;
    const k = attr.name.name;
    const val = attr.value;
    if (!t.isJSXExpressionContainer(val)) {
      return t.objectExpression([t.objectProperty(key(k), val || t.booleanLiteral(true))]);
    }
    let expr = val.expression;
    if (k === "ref" && t.isIdentifier(expr)) {
      expr = t.arrowFunctionExpression([t.identifier("$node")],
        t.assignmentExpression("=", expr, t.identifier("$node")));
    }
    const getter = t.objectMethod("get", key(k), [], t.blockStatement([t.returnStatement(expr)]));
    return t.objectExpression([getter]);
  }
  function children(node) {
    return t.react.buildChildren(node).map(child => t.isStringLiteral(child) ? child : lazy(child));
  }
  function element(path) {
    const head = path.node.openingElement;
    const tag = t.isJSXIdentifier(head.name) && /^[a-z]/.test(head.name.name)
      ? key(head.name.name) : name(head.name);
    const props = t.arrayExpression(head.attributes.map(property));
    path.replaceWith(t.callExpression(t.identifier("$zest"), [tag, props, ...children(path.node)]));
  }
  return { visitor: {
    Program: { exit(path) {
      path.unshiftContainer("body", t.importDeclaration([
        t.importSpecifier(t.identifier("$zest"), t.identifier("element"))
      ], key("@zest/web")));
    }},
    JSXElement: { exit: element },
    JSXFragment: { exit(path) { path.replaceWith(t.arrayExpression(children(path.node))); } }
  }};
}
