use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, ClearType},
};
use rand::Rng;
use std::{
    collections::VecDeque,
    io::{stdout, Write},
    time::{Duration, Instant},
};


#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: u16,
    y: u16,
}

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn main() -> std::io::Result<()> {
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    execute!(
        stdout,
        terminal::EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(ClearType::All)
    )?;

    let width: u16 = 40;
    let height: u16 = 20;

    let mut snake = VecDeque::new();
    snake.push_back(Point { x: 5, y: 5 });
    snake.push_back(Point { x: 4, y: 5 });
    snake.push_back(Point { x: 3, y: 5 });

    let mut direction = Direction::Right;

    let mut food = random_food(width, height);

    let tick_rate = Duration::from_millis(120);
    let mut last_tick = Instant::now();

    'game: loop {
        // инпут блять
        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                direction = match key.code {
                    KeyCode::Up if !matches!(direction, Direction::Down) => Direction::Up,
                    KeyCode::Down if !matches!(direction, Direction::Up) => Direction::Down,
                    KeyCode::Left if !matches!(direction, Direction::Right) => Direction::Left,
                    KeyCode::Right if !matches!(direction, Direction::Left) => Direction::Right,
                    KeyCode::Char('q') => break 'game,
                    _ => direction,
                };
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();

            let head = snake.front().unwrap();
            let new_head = match direction {
                Direction::Up => Point { x: head.x, y: head.y - 1 },
                Direction::Down => Point { x: head.x, y: head.y + 1 },
                Direction::Left => Point { x: head.x - 1, y: head.y },
                Direction::Right => Point { x: head.x + 1, y: head.y },
            };

            if new_head.x == 0 || new_head.y == 0 || new_head.x == width + 1 || new_head.y == height + 1 {
                break 'game;
            }

            if snake.contains(&new_head) {
                break 'game;
            }

            snake.push_front(new_head);

            if new_head.x == food.x && new_head.y == food.y {
                food = random_food(width, height);
            } else {
                snake.pop_back();
            }

            draw(&mut stdout, width, height, &snake, food)?;
        }
    }

    execute!(
        stdout,
        terminal::LeaveAlternateScreen,
        cursor::Show,
        terminal::Clear(ClearType::All)
    )?;
    terminal::disable_raw_mode()?;
    println!("Game Over beatch!??!");

    Ok(())
}




fn random_food(width: u16, height: u16) -> Point {
    let mut rng = rand::thread_rng();
    Point {
        x: rng.gen_range(1..=width),
        y: rng.gen_range(1..=height),
    }
}

fn draw(
    stdout: &mut std::io::Stdout,
    width: u16,
    height: u16,
    snake: &VecDeque<Point>,
    food: Point,
) -> std::io::Result<()> {
    execute!(stdout, terminal::Clear(ClearType::All))?;

    // Draw border
    for x in 0..=width + 1 {
        execute!(stdout, cursor::MoveTo(x, 0))?;
        print!("─");
        execute!(stdout, cursor::MoveTo(x, height + 1))?;
        print!("─");
    }

    for y in 0..=height + 1 {
        execute!(stdout, cursor::MoveTo(0, y))?;
        print!("│");
        execute!(stdout, cursor::MoveTo(width + 1, y))?;
        print!("│");
    }

    // Corners
    execute!(stdout, cursor::MoveTo(0, 0))?;
    print!("┌");
    execute!(stdout, cursor::MoveTo(width + 1, 0))?;
    print!("┐");
    execute!(stdout, cursor::MoveTo(0, height + 1))?;
    print!("└");
    execute!(stdout, cursor::MoveTo(width + 1, height + 1))?;
    print!("┘");

    for segment in snake {
        execute!(stdout, cursor::MoveTo(segment.x, segment.y))?;
        print!("█");
    }
    execute!(stdout, cursor::MoveTo(food.x, food.y))?;
    print!("*");

    stdout.flush()?;
    Ok(())
}
