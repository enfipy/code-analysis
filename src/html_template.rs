pub const HTML_TEMPLATE: &str = r#"<!doctype html>
  <html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Rust Code Analysis Report</title>
    <style>
      :root { --bg:#0b1020; --fg:#e6edf3; --muted:#9aa7b1; --accent:#4cc2ff; --warn:#ffb454; --bad:#ff7373; --good:#3fb950; --surface:rgba(255,255,255,0.04); --surface-2:rgba(255,255,255,0.06); --border:rgba(255,255,255,0.08); }
      body { font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, Helvetica, Arial, "Apple Color Emoji", "Segoe UI Emoji"; background: var(--bg); color: var(--fg); margin: 0; -webkit-font-smoothing: antialiased; -moz-osx-font-smoothing: grayscale; }
      .container { max-width: 1200px; margin: 0 auto; padding: 24px; }
      h1 { margin: 0 0 18px; font-size: 24px; text-align: center; letter-spacing: 0.2px; }
      h2 { margin: 16px 0 12px; font-size: 18px; }
      .summary { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; margin: 12px 0 16px; }
      .card { background: var(--surface); border: 1px solid var(--surface-2); border-radius: 12px; padding: 12px; box-shadow: 0 6px 20px rgba(0,0,0,0.25); }
      .muted { color: var(--muted); font-size: 12px; }
      .controls { display: grid; grid-template-columns: 1fr 220px 130px; gap: 10px; margin: 8px 0 12px; align-items: center; }
      input[type="search"], select, button.toggle, button.clear { width: 100%; padding: 10px 12px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.16); background: var(--surface-2); color: var(--fg); outline: none; transition: border-color .15s ease, background .15s ease, box-shadow .15s ease; }
      input[type="search"]:focus, select:focus { border-color: var(--accent); box-shadow: 0 0 0 3px rgba(76,194,255,0.15); background: rgba(255,255,255,0.08); }
      button.toggle, button.clear { cursor: pointer; user-select: none; }
      button.toggle:hover, button.clear:hover { background: rgba(255,255,255,0.12); }
      .table-wrap { overflow: auto; border-radius: 12px; border: 1px solid var(--surface-2); background: var(--surface); }
      table { width: 100%; border-collapse: separate; border-spacing: 0; font-size: 13px; }
      th, td { text-align: left; padding: 9px 12px; border-bottom: 1px solid rgba(255,255,255,0.08); white-space: nowrap; }
      th { position: sticky; top: 0; background: var(--surface-2); cursor: pointer; backdrop-filter: blur(6px); z-index: 3; }
      th.sort::after { content: ""; margin-left: 6px; border: 4px solid transparent; border-top-color: var(--muted); display: inline-block; transform: translateY(2px); }
      th.sort.asc::after { border-top-color: transparent; border-bottom-color: var(--muted); transform: translateY(-2px); }
      /* Row backgrounds via a CSS variable so sticky cells match */
      tbody tr { --row-bg: var(--surface); }
      tbody tr:nth-child(odd) { --row-bg: rgba(255,255,255,0.02); }
      tbody tr:hover { --row-bg: rgba(76,194,255,0.08); }
      tbody tr > td { background: var(--row-bg); }
      td.num { text-align: right; font-variant-numeric: tabular-nums; }
      td.num.good { color: var(--good); }
      td.num.warn { color: var(--warn); }
      td.num.bad { color: var(--bad); font-weight: 600; }
      td.file { position: sticky; left: 0; z-index: 2; background: var(--surface-2); backdrop-filter: blur(6px); box-shadow: 1px 0 0 0 var(--border), inset 0 1px 0 0 rgba(255,255,255,0.04); }
      th.file { position: sticky; left: 0; z-index: 4; background: var(--surface-2); box-shadow: 1px 0 0 0 var(--border); }
      td.file code { color: var(--fg); }
      details { margin-top: 16px; }
      details > summary { cursor: pointer; }
      .metrics { columns: 2; column-gap: 24px; }
      .metrics p { break-inside: avoid; margin: 6px 0; }

      /* Responsive controls */
      @media (max-width: 720px){
        .controls { grid-template-columns: 1fr; }
        #direction { width: auto; }
      }

      /* Responsive table columns: keep essentials on small screens */
      @media (max-width: 1100px){
        table th:nth-child(6), table td:nth-child(6), /* HALSTEAD */
        table th:nth-child(7), table td:nth-child(7), /* NARGS */
        table th:nth-child(8), table td:nth-child(8), /* NEXITS */
        table th:nth-child(9), table td:nth-child(9), /* NPM */
        table th:nth-child(10), table td:nth-child(10), /* NPA */
        table th:nth-child(11), table td:nth-child(11), /* NOM */
        table th:nth-child(12), table td:nth-child(12) /* ABC */
        { display:none; }
      }
      @media (max-width: 820px){
        table th:nth-child(4), table td:nth-child(4), /* WMC */
        table th:nth-child(15), table td:nth-child(15), /* PLOC */
        table th:nth-child(16), table td:nth-child(16), /* CLOC */
        table th:nth-child(17), table td:nth-child(17) /* BLANK */
        { display:none; }
      }
    </style>
  </head>
  <body>
    <main class="container">
    <h1>Rust Code Analysis Report</h1>
    <div class="summary">
      <div class="card"><div class="muted">Files analyzed</div><div id="filesCount" style="font-size:28px;font-weight:600"></div></div>
      <div class="card"><div class="muted">Total SLOC</div><div id="totalSloc" style="font-size:28px;font-weight:600"></div></div>
      <div class="card"><div class="muted">Total Cyclomatic</div><div id="totalCyclo" style="font-size:28px;font-weight:600"></div></div>
      <div class="card"><div class="muted">Total Cognitive</div><div id="totalCogn" style="font-size:28px;font-weight:600"></div></div>
    </div>

      <section class="card">
      <h2>All files</h2>
        <div class="controls">
      <input id="search" type="search" placeholder="Filter by file path..." />
          <select id="sortBy">
            <option value="cognitive">COGNITIVE</option>
            <option value="cc">CC (Cyclomatic)</option>
            <option value="wmc">WMC</option>
            <option value="mi">MI (VS)</option>
            <option value="halstead">HALSTEAD</option>
            <option value="nargs">NARGS</option>
            <option value="nexits">NEXITS</option>
            <option value="npm">NPM</option>
            <option value="npa">NPA</option>
            <option value="nom">NOM</option>
            <option value="abc">ABC</option>
            <option value="lloc">LLOC</option>
            <option value="sloc">SLOC</option>
            <option value="ploc">PLOC</option>
            <option value="cloc">CLOC</option>
            <option value="blank">BLANK</option>
          </select>
          <button id="direction" class="toggle" title="Toggle sort direction">Descending</button>
        </div>
        <div class="table-wrap" id="all"></div>
      </section>

      <details>
        <summary>Metrics glossary</summary>
        <div class="metrics">
          <p><strong>ABC</strong>: it measures the size of a source code by counting the number of Assignments (A), Branches (B) and Conditions (C).</p>
          <p><strong>BLANK</strong>: it counts the number of blank lines in a source file.</p>
          <p><strong>CC</strong>: it calculates the Cyclomatic complexity examining the control flow of a program.</p>
          <p><strong>CLOC</strong>: it counts the number of comments in a source file.</p>
          <p><strong>COGNITIVE</strong>: it calculates the Cognitive complexity, measuring how complex it is to understand a unit of code.</p>
          <p><strong>HALSTEAD</strong>: it is a suite that provides a series of information. Sorted by volume.</p>
          <p><strong>LLOC</strong>: it counts the number of logical lines (statements) contained in a source file.</p>
          <p><strong>MI</strong>: it is a suite that allows to evaluate the maintainability of a software. Uses Visual Studio variant.</p>
          <p><strong>NARGS</strong>: it counts the number of arguments of a function/method (average per file).</p>
          <p><strong>NEXITS</strong>: it counts the number of possible exit points from a method/function.</p>
          <p><strong>NOM</strong>: it counts the number of functions and closures in a file/trait/class.</p>
          <p><strong>NPA</strong>: it counts the number of public attributes in classes/interfaces.</p>
          <p><strong>NPM</strong>: it counts the number of public methods in classes/interfaces.</p>
          <p><strong>PLOC</strong>: it counts the number of physical lines (instructions) contained in a source file.</p>
          <p><strong>SLOC</strong>: it counts the number of lines in a source file.</p>
          <p><strong>WMC</strong>: it sums the Cyclomatic complexity of every method defined in a class.</p>
    </div>
      </details>
    </main>

    <script>
      const data = __DATA__;
      function sum(key){ return data.reduce((s,x)=>s+(Number(x[key])||0),0); }
      function fmt(n){ return new Intl.NumberFormat().format(n); }
      document.getElementById('filesCount').textContent = fmt(data.length);
      document.getElementById('totalSloc').textContent = fmt(sum('sloc'));
      document.getElementById('totalCyclo').textContent = fmt(sum('cc'));
      document.getElementById('totalCogn').textContent = fmt(sum('cognitive'));

      const container = document.getElementById('all');
      const searchEl = document.getElementById('search');
      const sortByEl = document.getElementById('sortBy');
      const dirBtn = document.getElementById('direction');
      let sortKey = sortByEl.value;
      let asc = false;

      function headerCell(label, key){
        const base = key === 'file' ? 'file ' : '';
        const cls = base + 'sort' + (sortKey===key ? (' ' + (asc ? 'asc' : '')) : '');
        return '<th class="' + cls + '" data-key="' + key + '">' + label + '</th>';
      }

      function severity(key, value){
        if (key === 'mi') { if (value < 20) return 'bad'; if (value < 50) return 'warn'; return 'good'; }
        if (key === 'cognitive' || key === 'cc') { if (value > 100) return 'bad'; if (value > 60) return 'warn'; }
        return '';
      }

      function tdNum(key, value, decimals){
        const num = Number(value||0);
        const cls = severity(key, num);
        const text = (typeof decimals === 'number') ? num.toFixed(decimals) : num;
        return '<td class="num ' + (cls||'') + '" data-k="' + key + '">' + text + '</td>';
      }

      function render(){
        const filter = (searchEl.value || '').toLowerCase();
        const rows = data
          .filter(function(x){ return x.file.toLowerCase().includes(filter); })
          .sort(function(a,b){
            if (sortKey === 'file') return asc ? a.file.localeCompare(b.file) : b.file.localeCompare(a.file);
            const av = Number(a[sortKey]||0); const bv = Number(b[sortKey]||0);
            return asc ? av - bv : bv - av;
          });

        const head = '<thead><tr>'+
          headerCell('File','file')+
          headerCell('COGNITIVE','cognitive')+
          headerCell('CC','cc')+
          headerCell('WMC','wmc')+
          headerCell('MI (VS)','mi')+
          headerCell('HALSTEAD','halstead')+
          headerCell('NARGS','nargs')+
          headerCell('NEXITS','nexits')+
          headerCell('NPM','npm')+
          headerCell('NPA','npa')+
          headerCell('NOM','nom')+
          headerCell('ABC','abc')+
          headerCell('LLOC','lloc')+
          headerCell('SLOC','sloc')+
          headerCell('PLOC','ploc')+
          headerCell('CLOC','cloc')+
          headerCell('BLANK','blank')+
          '</tr></thead>';

        const body = '<tbody>' + rows.map(function(r){
          return '<tr>' +
            '<td class="file"><code>'+ r.file +'</code></td>'+
            tdNum('cognitive', r.cognitive) +
            tdNum('cc', r.cc) +
            tdNum('wmc', r.wmc) +
            tdNum('mi', r.mi) +
            tdNum('halstead', r.halstead, 2) +
            tdNum('nargs', r.nargs, 2) +
            tdNum('nexits', r.nexits) +
            tdNum('npm', r.npm) +
            tdNum('npa', r.npa) +
            tdNum('nom', r.nom) +
            tdNum('abc', r.abc) +
            tdNum('lloc', r.lloc) +
            tdNum('sloc', r.sloc) +
            tdNum('ploc', r.ploc) +
            tdNum('cloc', r.cloc) +
            tdNum('blank', r.blank) +
          '</tr>';
        }).join('') + '</tbody>';

        container.innerHTML = '<table>' + head + body + '</table>';
      }

      render();

      // Events
      searchEl.addEventListener('input', render);
      sortByEl.addEventListener('change', function(){ sortKey = sortByEl.value; render(); });
      dirBtn.addEventListener('click', function(){ asc = !asc; dirBtn.textContent = asc ? 'Ascending' : 'Descending'; render(); });
      document.addEventListener('click', function(e){
        var t = e.target;
        if (t && t.matches && t.matches('th[data-key]')){
          var key = t.getAttribute('data-key');
          if (!key) return;
          if (sortKey === key) asc = !asc; else { sortKey = key; asc = false; try{ sortByEl.value = key; } catch(_){} }
          dirBtn.textContent = asc ? 'Ascending' : 'Descending';
          render();
        }
      });
    </script>
  </body>
  </html>
"#;
