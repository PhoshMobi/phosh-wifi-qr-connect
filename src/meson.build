conf = configuration_data()
conf.set_quoted('GETTEXT_PACKAGE', meson.project_name())
conf.set_quoted('LOCALE_DIR', get_option('prefix') / get_option('localedir'))
conf.set_quoted('APP_ID', app_id)
configure_file(input: 'config.rs.in', output: 'config.rs', configuration: conf)

run_command(
  'cp',
  meson.project_build_root() / 'src' / 'config.rs',
  meson.project_source_root() / 'src' / 'config.rs',
  check: true,
)

bin = meson.project_name()
custom_target(
  bin,
  build_by_default: true,
  build_always_stale: true,
  console: true,
  install: true,
  install_dir: get_option('bindir'),
  env: cargo_env,
  output: bin,
  command: [
    cargo,
    'build',
    cargo_args,
    '&&',
    'cp',
    meson.project_build_root() / 'target' / cargo_target / bin,
    '@OUTPUT@',
  ],
)
