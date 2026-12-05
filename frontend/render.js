function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = text;
  return node;
}

function definition(parent, label, text) {
  if (text == null) return;
  const field = element("div");
  field.append(element("dt", null, label), element("dd", null, text));
  parent.append(field);
}

function partyCard(label, party) {
  const section = element("section");
  const name = party.organization ?? [party.given_name, party.family_name].filter(Boolean).join(" ");
  section.append(element("h2", null, label), element("p", null, name || "—"));
  return section;
}

function itemsTable(lines, t) {
  const table = element("table", "items");
  const head = table.createTHead().insertRow();
  for (const key of ["description", "quantity", "unit_price", "vat", "line_total"]) {
    const cell = element("th", null, t(key));
    cell.scope = "col";
    head.append(cell);
  }

  const body = table.createTBody();
  for (const line of lines) {
    const row = body.insertRow();
    for (const value of [line.description, line.quantity, line.unit_price, line.vat_rate, line.total]) {
      row.insertCell().textContent = value ?? "—";
    }
  }
  return table;
}

function invoicePaper(invoice, body, index, t) {
  const paper = element("article", "paper");
  const header = element("header", "invoice-header");
  const title = element("h1", "invoice-number", body.number ?? t("invoice"));
  title.id = `invoice-title-${index}`;
  paper.setAttribute("aria-labelledby", title.id);

  if (body.number != null) {
    header.append(element("p", "invoice-label", t("invoice")));
  }
  header.append(title);

  const metadata = element("dl", "invoice-meta");
  definition(metadata, t("date"), body.date);
  definition(metadata, t("type"), body.document_type);
  definition(metadata, t("currency"), body.currency);
  definition(metadata, t("format"), invoice.format);
  header.append(metadata);
  paper.append(header);

  const parties = element("div", "parties");
  parties.append(partyCard(t("supplier"), invoice.supplier), partyCard(t("customer"), invoice.customer));
  paper.append(parties);

  if (body.lines.length > 0) {
    const heading = element("h2", "items-title", t("items"));
    heading.id = `items-title-${index}`;
    const table = itemsTable(body.lines, t);
    table.setAttribute("aria-labelledby", heading.id);
    paper.append(heading, table);
  }

  if (body.total != null) {
    const total = element("dl", "invoice-total");
    const display = [body.total, body.currency].filter(value => value != null).join(" ");
    total.append(element("dt", null, t("total")), element("dd", null, display));
    paper.append(total);
  }

  return paper;
}

export function renderInvoice(container, invoice, t) {
  const papers = invoice.bodies.map((body, index) => invoicePaper(invoice, body, index, t));
  container.replaceChildren(...papers);
  return papers;
}
