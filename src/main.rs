use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures::{FutureExt, StreamExt};
use ratatui::layout::Constraint::Length;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint::Percentage, Layout},
    style::Style,
    symbols,
    widgets::{Block, Paragraph},
};
use tui_input::{Input, backend::crossterm::to_input_request};

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal).await;
    ratatui::restore();
    result
}
#[derive(Debug, Default)]
enum Focus {
    #[default]
    User,
    Password,
}

#[derive(Debug, Default)]
pub struct App {
    /// Is the application running?
    running: bool,
    // Event stream.
    event_stream: EventStream,
    input_user: Input,
    input_password: Input,
    focus: Focus,
    show_password: bool,
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self {
            input_user: Input::default(),
            input_password: Input::default(),
            focus: Focus::User,
            show_password: false,
            ..Self::default()
        }
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_crossterm_events().await?;
        }
        Ok(())
    }

    /// Renders the user interface.
    ///
    /// This is where you add new widgets. See the following resources for more information:
    /// - <https://docs.rs/ratatui/latest/ratatui/widgets/index.html>
    /// - <https://github.com/ratatui/ratatui/tree/master/examples>
    fn draw(&mut self, frame: &mut Frame) {
        let size = frame.area();
        let instructions = "• Tab: alternar  • Enter: confirmar\n• Ctrl+R: mostrar/ocultar senha  • Esc/Q/Ctrl+C: sair";

        let block = Block::bordered()
            .border_set(symbols::border::DOUBLE)
            .border_style(Style::new().blue())
            .title("Login")
            .title_bottom(instructions)
            .title_alignment(ratatui::layout::Alignment::Center);

        frame.render_widget(block, size);

        let [input_user, input_password, _texto_orientacao] =
            Layout::vertical([Length(3), Length(3), Length(3)])
                .areas(frame.area().centered(Percentage(30), Length(9)));

        let user_border = match self.focus {
            Focus::User => Style::new().red(),
            Focus::Password => Style::new().dim(),
        };
        let password_border = match self.focus {
            Focus::User => Style::new().dim(),
            Focus::Password => Style::new().red(),
        };

        frame.render_widget(
            Paragraph::new(self.input_user.value()).block(
                Block::bordered()
                    .border_set(symbols::border::DOUBLE)
                    .border_style(user_border)
                    .title("Usuário"),
            ),
            input_user,
        );

        frame.render_widget(
            Paragraph::new(self.display_password()).block(
                Block::bordered()
                    .border_set(symbols::border::DOUBLE)
                    .border_style(password_border)
                    .title("Senha"),
            ),
            input_password,
        );

        let cursor_offset = match self.focus {
            Focus::User => self.input_user.cursor() + 1,
            Focus::Password => self.input_password.cursor() + 1,
        };

        let (cursor_col, cursor_row) = match self.focus {
            Focus::User => (input_user.x + cursor_offset as u16, input_user.y + 1),
            Focus::Password => (
                input_password.x + cursor_offset as u16,
                input_password.y + 1,
            ),
        };

        frame.set_cursor_position((cursor_col, cursor_row));
    }

    /// Reads the crossterm events and updates the state of [`App`].
    async fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        let event = self.event_stream.next().fuse().await;
        match event {
            Some(Ok(evt)) => match evt {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
            (KeyModifiers::NONE, KeyCode::Tab) => {
                self.focus = match self.focus {
                    Focus::User => Focus::Password,
                    Focus::Password => Focus::User,
                }
            }
            (KeyModifiers::CONTROL, KeyCode::Char('r') | KeyCode::Char('R')) => {
                self.show_password = !self.show_password;
            }
            // Add other key handlers here.
            _ => {
                // Forward all other key events to the focused input
                let event = Event::Key(key);
                if let Some(input_event) = to_input_request(&event) {
                    match self.focus {
                        Focus::User => self.input_user.handle(input_event),
                        Focus::Password => self.input_password.handle(input_event),
                    };
                }
            }
        }
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }

    fn display_password(&self) -> String {
        if self.show_password {
            self.input_password.value().to_string()
        } else {
            "*".repeat(self.input_password.value().len())
        }
    }
}
