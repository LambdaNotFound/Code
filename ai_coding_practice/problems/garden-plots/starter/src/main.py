"""Prints a plan for the small garden."""

from garden import load_garden
from planning import plan_crops


def main():
    plan = plan_crops(load_garden("data/small_garden.txt"))
    for plot, crop in sorted(plan.items()):
        print(f"{plot}: {crop}")


if __name__ == "__main__":
    main()
