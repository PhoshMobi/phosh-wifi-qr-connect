project('phosh-wifi-qr-connect', 'rust',
  version: '0.0.0',
  license: ['GPL-3.0'],
  meson_version: '>= 0.59.0',
  default_options: [ 'warning_level=2', ],
)

app_id = 'mobi.phosh.WifiQrConnect'

fs = import('fs')
gnome = import('gnome')
i18n = import('i18n')

cargo = find_program('cargo')
cargo_args = ['--manifest-path', meson.project_source_root() / 'Cargo.toml']
cargo_args += ['--target-dir', meson.project_build_root() / 'target']

if get_option('debug')
  cargo_target = 'debug'
else
  cargo_args += ['--release']
  cargo_target = 'release'
endif

cargo_env = environment()
cargo_env.set('CARGO_HOME', meson.project_build_root() / 'cargo')

subdir('po')
subdir('data')
subdir('src')

gnome.post_install(
  update_desktop_database: true,
)
