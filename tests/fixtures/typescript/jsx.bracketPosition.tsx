// @ts-nocheck

// When JSX attributes span several lines, the closing `>` goes on its own line.

export const Card = () => (
  <div
    className="card"
    id="main-card"
    role="region"
    aria-label="A card with a fairly long label"
    data-test="card-element"
  >
    Content
  </div>
);
