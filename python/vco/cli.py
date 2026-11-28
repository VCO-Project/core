import click
from vco._vco import Repository

@click.group()
def cli():
    """VCO — Version Control Open."""

@cli.command()
def init():
    repo = Repository.init(".")
    click.echo(f"Initialized in {repo.root}/.vco")
