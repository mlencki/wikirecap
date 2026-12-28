import { type Size, boundsOf } from '../resources/js/boxes';
import { perDay } from '../resources/js/days';
import { type Task, cloudTask, storyTask } from '../resources/js/fill';
import { type Measure, type Placed, type Sizing, cluster, roomInStory, wordSpaceOf } from '../resources/js/layout';
import { loadFonts, measureWith } from '../resources/js/measure';
import type { ShownPage } from '../resources/js/page';
import { areaOf, largestScale, planPage } from '../resources/js/plan';
import { spanOf } from '../resources/js/steps';

/** The part of `capacity.ts` that runs in the browser, because only there are the fonts. */
export interface Measured {
    /** Titles with the gaps around them, in parts of the screen, just before the placement finds no places. */
    capacities: { name: string; blocks: number; capacity: number }[];
    /** Titles of a story in a cloud with their gaps, in parts of the box around them all. */
    packings: { name: string; packing: number }[];
}

export async function measureAll(pages: ShownPage[], screens: Size[]): Promise<Measured> {
    await loadFonts();
    const measure = measureWith();
    const measured: Measured = { capacities: [], packings: [] };
    for (const { width, height } of screens) {
        for (const page of pages) {
            const [kind, task] = taskOf(page, width, height, measure);
            const plan = planPage(task.page);
            const placed = plan && mostPlaced(task, plan.count, plan.sizing.contrast);
            // Where not even the smallest sizes find places, nothing is known about how much fits.
            if (plan && placed) {
                const sizes = task.page.blocks.slice(0, plan.count).map(({ sizeAt }) => sizeAt(placed));
                const capacity = areaOf(sizes, task.page.gapFor(plan.count)) / (width * height);
                measured.capacities.push({ name: `${width} × ${height} ${kind}`, blocks: plan.count, capacity });
                if (page.component === 'Month') {
                    const clusters = page.props.stories
                        .slice(0, plan.count)
                        .map((story) => cluster(story, plan.sizing, width, height, measure))
                        .filter((titles) => titles.length > 1);
                    measured.packings.push(
                        ...clusters.map((titles) => ({
                            name: `${width} × ${height}`,
                            packing: packingOf(titles, measure),
                        })),
                    );
                }
            }
        }
    }
    return measured;
}

function taskOf({ component, props }: ShownPage, width: number, height: number, measure: Measure): [string, Task] {
    switch (component) {
        case 'Story':
            return [
                props.clicks.length > 0 ? 'story with streams' : 'story without streams',
                storyTask(props.titles, props.clicks, width, height, measure),
            ];
        case 'Month':
            return ['month', cloudTask(props.stories, width, height, measure)];
        case 'Year':
            return ['year', cloudTask(perDay(props.stories, props.steps), width, height, measure, spanOf(props.steps))];
        case 'Article':
            throw new Error('An article has a layout of its own');
    }
}

/**
 * Sizes at which so many blocks still find places, and just above which they do not, or nothing when they find none at
 * any. Looked for as the plan looks for its own.
 */
function mostPlaced({ page, place }: Task, count: number, contrast: number): Sizing | null {
    const isPlaced = (sizing: Sizing) => place({ count, sizing, load: 1 }) !== null;
    if (!isPlaced({ scale: 0, contrast })) {
        return null;
    }
    return { scale: largestScale(page, { count, scale: 0, contrast }, isPlaced), contrast };
}

function packingOf(titles: Placed[], measure: Measure): number {
    const bounds = boundsOf(titles.map(({ box }) => box));
    const texts = titles.map((title) => ({ ...title.box, wordSpace: wordSpaceOf(title, measure) }));
    return roomInStory(texts) / (bounds.width * bounds.height);
}
