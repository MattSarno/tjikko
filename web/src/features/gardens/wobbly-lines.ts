type Point = { x: number; y: number };

const STEP = 14;
const CORNER = 26;
const CORNER_STEPS = 5;

export function wobblyBox(width: number, height: number): string {
  const right = width - CORNER;
  const bottom = height - CORNER;

  const outline = [
    ...straight({ x: CORNER, y: 0 }, { x: right, y: 0 }),
    ...corner({ x: right, y: CORNER }, -90),
    ...straight({ x: width, y: CORNER }, { x: width, y: bottom }),
    ...corner({ x: right, y: bottom }, 0),
    ...straight({ x: right, y: height }, { x: CORNER, y: height }),
    ...corner({ x: CORNER, y: bottom }, 90),
    ...straight({ x: 0, y: bottom }, { x: 0, y: CORNER }),
    ...corner({ x: CORNER, y: CORNER }, 180),
  ];

  return smoothLoop(outline.map(({ x, y }) => ({ x: x + wobble(y), y: y + wobble(x) })));
}

export function wobblyLine(y: number, width: number): string {
  const points: string[] = [];

  for (let x = 0; x < width + STEP; x += STEP) {
    points.push(`${x} ${y + wobble(x + y)}`);
  }

  return `M${points.join("L")}`;
}

function wobble(distance: number): number {
  return Math.sin(distance / 61) * 2.2 + Math.sin(distance / 27) * 1.1;
}

function straight(from: Point, to: Point): Point[] {
  const length = Math.hypot(to.x - from.x, to.y - from.y);
  const steps = Math.ceil(length / STEP);
  const points: Point[] = [];

  for (let step = 0; step < steps; step++) {
    const done = step / steps;
    points.push({ x: from.x + (to.x - from.x) * done, y: from.y + (to.y - from.y) * done });
  }

  return points;
}

function corner(center: Point, startDegrees: number): Point[] {
  const points: Point[] = [];

  for (let step = 0; step < CORNER_STEPS; step++) {
    const angle = ((startDegrees + (90 * step) / CORNER_STEPS) * Math.PI) / 180;
    points.push({
      x: center.x + CORNER * Math.cos(angle),
      y: center.y + CORNER * Math.sin(angle),
    });
  }

  return points;
}

function smoothLoop(points: Point[]): string {
  let path = "";

  points.forEach((point, index) => {
    const next = points[(index + 1) % points.length];
    const middle = `${(point.x + next.x) / 2} ${(point.y + next.y) / 2}`;

    path += path === "" ? `M${middle}` : `Q${point.x} ${point.y} ${middle}`;
  });

  const [first, second] = points;
  return `${path}Q${first.x} ${first.y} ${(first.x + second.x) / 2} ${(first.y + second.y) / 2}Z`;
}
