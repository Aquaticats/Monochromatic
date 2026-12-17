// Fixture: querySelector without generic should be banned.
// Expected violation: no-restricted-syntax(require-queryselector-generic)

function pick(): Element {
  const found = document.querySelector('.target');
  if (found === null)
    throw new Error('target not found',);
  return found;
}

void pick;

export {};
